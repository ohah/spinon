import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,writeFileSync,rmSync,readFileSync,readdirSync,existsSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {readReport} from '../src/publisher.mjs';

const gc={applied:false,targets:1,graphs:0,objects:2,logicalBytes:11};
const transfer={snapshotId:'B',wireBytes:120,fetchedObjects:2,reusedObjects:1,gzipObjects:1,fetchedBytes:40};
const sizes={metadataBytes:90,payloadBytes:30,reusedBytes:8,targetBytes:48,gzipSavingsBytes:10};
const published={baseSnapshotId:'A',snapshotId:'B',sequence:1,writtenObjects:2,reusedObjects:1,affectedScope:'app'};
const pulled={updated:true,snapshotId:'B',fetchedObjects:2,reusedObjects:1};
const success=data=>JSON.stringify({ok:true,data});
const invoke=(data,command,apply=false)=>readReport({ok:true,out:success(data),error:0},command,apply);
const problem=reason=>error=>error.code==='TOOLCHAIN'&&error.details?.reason===reason;

test('발행기 성공 자료의 명령과 누락되거나 추가된 필드를 대조한다',()=>{
  for(const [command,data] of [
    ['gc-local',gc],['publish-local',published],['pull-local',pulled],
    ['pull-local',{updated:false,snapshotId:null}],['measure-local',{...transfer,sizes}],
    ['pack-local',transfer],['unpack-stdin',transfer],
  ]){
    assert.deepEqual(invoke(data,command),data);
    for(const key of Object.keys(data)){
      assert.throws(()=>invoke({...data,[key]:undefined},command),problem('InvalidReport'));
    }
    assert.throws(()=>invoke({...data,extra:'비공개'},command),problem('InvalidReport'));
    assert.throws(()=>invoke(data,command==='gc-local'?'publish-local':'gc-local'),problem('InvalidReport'));
  }
  assert.equal(invoke({...gc,applied:true},'gc-local',true).applied,true);
  assert.throws(()=>invoke(gc,'gc-local',true),problem('InvalidReport'));
  for(const patch of [{targets:0},{targets:257},{applied:1},{logicalBytes:'1'},{graphs:null}]){
    assert.throws(()=>invoke({...gc,...patch},'gc-local'),problem('InvalidReport'));
  }
  for(const patch of [{sequence:0},{snapshotId:'A'},{affectedScope:'module'},{baseSnapshotId:' '}])
    assert.throws(()=>invoke({...published,...patch},'publish-local'),problem('InvalidReport'));
  for(const patch of [{snapshotId:null},{updated:false},{reusedObjects:1.5}])
    assert.throws(()=>invoke({...pulled,...patch},'pull-local'),problem('InvalidReport'));
  for(const patch of [{gzipObjects:3},{wireBytes:0},{snapshotId:' A'},{fetchedBytes:-1}])
    assert.throws(()=>invoke({...transfer,...patch},'unpack-stdin'),problem('InvalidReport'));
  for(const key of Object.keys(sizes)){
    const bad={...sizes,[key]:sizes[key]+1};
    assert.throws(()=>invoke({...transfer,sizes:bad},'measure-local'),problem('InvalidReport'));
  }
});

test('전송 형식과 그래프 원본의 최대 바이트 수를 구별한다',()=>{
  const wireBytes=264*1024*1024;
  const fetchedBytes=256*1024*1024;
  const largest={...transfer,wireBytes,fetchedBytes,fetchedObjects:4,gzipObjects:0};
  assert.deepEqual(invoke(largest,'pack-local'),largest);
  assert.throws(()=>invoke({...largest,wireBytes:wireBytes+1},'unpack-stdin'),problem('InvalidReport'));
  assert.throws(()=>invoke({...largest,fetchedBytes:fetchedBytes+1},'pack-local'),problem('InvalidReport'));
  const more={...sizes,reusedBytes:fetchedBytes,targetBytes:fetchedBytes+transfer.fetchedBytes};
  assert.throws(()=>invoke({...transfer,sizes:more},'measure-local'),problem('InvalidReport'));
});

test('종료 상태와 보고가 다르면 저장소나 순번 오류로 해석하지 않는다',()=>{
  for(const out of ['null','true','[]','{}','{"ok":true}',success(null),success([]),
    '{"ok":false,"error":"Stale"}',success(gc).replace('"ok"', '"ok":false,"\\u006fk"'),
    success(gc).replace('"targets":1','"targets":1e0')]){
    assert.throws(()=>readReport({ok:true,error:0,out},'gc-local'),e=>e.code==='TOOLCHAIN');
  }
  for(const [error,reason] of [['ENOENT','Unavailable'],['ENOBUFS','OutputLimit'],
    ['ETIMEDOUT','Timeout'],['INTERRUPTED','Interrupted'],['EACCES','Unavailable'],['未知','Execution']]){
    assert.throws(()=>readReport({ok:false,error,out:success(gc)},'gc-local'),problem(reason));
  }
  for(const error of [1,101]){
    assert.throws(()=>readReport({ok:false,error,out:success(gc)},'gc-local'),problem('InvalidReport'));
  }
  assert.throws(()=>readReport({ok:false,error:101,out:'{"ok":false,"error":"Busy"}'},'gc-local'),
    problem('InvalidReport'));
  for(const error of ['Size','Replay','Expired','Stale','Busy','InsufficientSpace','Io(NotFound)',
    'Graph(Read(PermissionDenied))','Graph(Format)']){
    const code=['Replay','Expired','Stale','Busy'].includes(error)?'STALE':'PROJECT';
    const out=JSON.stringify({ok:false,error});
    assert.throws(()=>readReport({ok:false,error:1,out},'gc-local'),
      e=>e.code===code&&e.details.reason===error);
  }
});

test('검증 실패의 원인별 안내는 종료 분류와 기계 판독용 사유를 유지한다',()=>{
  const cases=[
    ['Incompatible',/스냅샷.*진입점/],
    ['Graph(Incompatible)',/앱 ID.*플랫폼.*아키텍처.*런타임/],
    ['Signature',/서명.*공개 키/],
    ['Integrity',/매니페스트.*해시/],
    ['Graph(Integrity)',/객체.*길이.*해시/],
  ];
  for(const [reason,hint] of cases){
    const out=JSON.stringify({ok:false,error:reason});
    for(const command of ['publish-local','pack-local','measure-local','pull-local','gc-local','unpack-stdin']){
      assert.throws(()=>readReport({ok:false,error:1,out},command),error=>{
        assert.equal(error.code,'PROJECT');
        assert.deepEqual(error.details,{reason});
        assert.match(error.message,hint);
        return true;
      });
    }
  }
});

test('Rust가 보낸 큰 순번과 파일 바이트 합은 원래 JSON 숫자로 출력한다',()=>{
  for(const [command,example,key] of [['publish-local',published,'sequence'],['gc-local',gc,'logicalBytes']]){
    for(const raw of ['9007199254740993','18446744073709551614','18446744073709551616']){
      const out=success({...example,[key]:'replace'}).replace('"replace"',raw);
      const read=()=>readReport({ok:true,out,error:0},command);
      if(raw==='18446744073709551616')assert.throws(read,problem('InvalidReport'));
      else assert.equal(success(read()),out);
    }
  }
});

test('실제 CLI는 도구의 출력과 개인 경로를 내보내지 않고 한 번만 실행한다',t=>{
  const root=mkdtempSync(join(tmpdir(),'spinon-report-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const cargo=join(root,'cargo');
  const calls=join(root,'calls');
  const program=join(root,'spinon-publish');
  const scratch=mkdtempSync(join(root,'bin-'));
  const artifact=JSON.stringify({reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:program});
  const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
  function check(index,reason,status=0,signal=false){
    const env={...process.env,PATH:root,TMPDIR:scratch,TMP:scratch,TEMP:scratch,SPINON_TEST_ARTIFACT:artifact};
    const response=spawnSync(process.execPath,[cli,'gc-local','--store',root,'--targets',join(root,'비공개'),'--json'],
      {encoding:'utf8',timeout:10000,env});
    assert.equal(response.status,reason?4:0,response.stdout);
    assert.equal(response.stderr,'');
    assert.deepEqual(readdirSync(scratch),[]);
    assert(!response.stdout.includes('비공개')&&!response.stdout.includes(root));
    const packet=JSON.parse(response.stdout);
    if(reason){
      assert.equal(packet.error.code,'TOOLCHAIN');
      const details={reason};
      if(!signal&&status!==null)details.exitCode=status;
      assert.deepEqual(packet.error.details,details);
    }else assert.deepEqual(packet.data,gc);
    assert.equal(existsSync(calls)?readFileSync(calls,'utf8'):'','x'.repeat(index));
  }
  check(0,'Unavailable',null);
  for(const [body,reason,code] of [
    ['exit 101','BuildFailed',101],
    ['printf invalid','BuildReport',0],
    ['printf "{}"','BuildReport',0],
    ['printf "%s\\n%s" "$SPINON_TEST_ARTIFACT" "$SPINON_TEST_ARTIFACT"','BuildReport',0],
    ['printf %s "$SPINON_TEST_ARTIFACT"','Prepare',null],
  ]){
    writeFileSync(cargo,'#!/bin/sh\n'+body+'\n',{mode:0o700});
    check(0,reason,code);
  }
  // 도구를 빌드한 뒤 실행 경로를 바꿔도 현재 호출은 같은 사본을 읽어야 한다.
  const build=['#!/bin/sh','test "$1" = build || exit 101',
    'printf %s "$SPINON_TEST_ARTIFACT"'].join('\n');
  writeFileSync(cargo,build+'\n',{mode:0o700});
  const trials=[
    ['EmptyReport','',101],['InvalidJson','비공개',0],['InvalidReport',success(pulled),0],
    ['InvalidReport','{"ok":true}',0],['InvalidReport','{"ok":false,"error":"비공개"}',1],
    ['InvalidReport','{"ok":false,"error":"Io(PrivateName)"}',1],
    ['InvalidReport',success(gc),1],['Interrupted','',0,true],[null,success(gc),0],
  ];
  for(const [i,[reason,out,status,signal]] of trials.entries()){
    const script=['#!/bin/sh','set -eu',
      'printf replaced > "$PATH/replacement"','/bin/mv -f "$PATH/replacement" "$PATH/spinon-publish"',
      'test -x "$0" || exit 102','printf x >> "$PATH/calls"','printf 비공개 >&2',
      signal?'kill -TERM $$':"printf '%s' '"+out+"'","exit "+status].join('\n');
    rmSync(program,{force:true});
    writeFileSync(program,script+'\n',{mode:0o700});
    check(i+1,reason,status,signal);
  }
});
