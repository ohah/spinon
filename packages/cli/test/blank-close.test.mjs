// 명령 기록은 항상 남긴다. --chrome에서는 같은 지점에서 전용 Chrome의 응답을 보류한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as wait} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const live=process.argv.includes('--chrome');
const chrome=process.env.AGENT_BROWSER_BIN||'agent-browser';
const real=(...args)=>execFileSync(chrome,args,{encoding:'utf8',timeout:30000});
const sessions=()=>JSON.parse(real('session','list','--json')).data.sessions;

function recorder(mode,own) {
  return `#!${process.execPath}
const {execFileSync}=require('node:child_process');
const {appendFileSync,existsSync,readFileSync,writeFileSync,unlinkSync}=require('node:fs');
const args=process.argv.slice(2),[option,id]=args;
const live=${live},mode=${JSON.stringify(mode)},other=${JSON.stringify(own)};
const log=row=>appendFileSync('log',JSON.stringify(row)+'\\n');
const invoke=()=>execFileSync(${JSON.stringify(chrome)},args,{encoding:'utf8',timeout:30000});
if(option==='session'){
  if(args.join(' ')!=='session list --json')process.exit(2);
  const sessions=live?JSON.parse(invoke()).data.sessions:other.slice();
  if(!live&&existsSync('owned'))sessions.push(readFileSync('owned','utf8'));
  log(['list',sessions]);
  if(mode==='bad-list')console.log('invalid');
  else console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
if(option!=='--session'||other.includes(id)||!/^(dom|sc-diag|observe|sc-ui)-[a-f0-9-]{36}$/.test(id))process.exit(3);
const flags=args[2]==='--args',action=args[flags?4:2];
const scale=flags?Number(args[3].split('=')[1]):undefined;
log([action,id,scale]);
if(action==='open'){
  if(args.at(-1)!=='about:blank'||existsSync('owned'))process.exit(4);
  writeFileSync('owned',id);
  writeFileSync('scale',String(scale));
}else if(readFileSync('owned','utf8')!==id)process.exit(5);
let output=live?invoke():'';
if(action===mode){
  writeFileSync('ready',id);
  for(let i=0;i<1200&&!existsSync('release');i++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!existsSync('release'))process.exit(6);
}
if(action==='close'){
  if(mode==='retry'&&!existsSync('retry'))writeFileSync('retry','');
  else unlinkSync('owned');
  if(mode==='double')throw Error('close failed');
}
if(action==='eval'&&!live){
  if(mode==='double')throw Error('evaluation failed');
  const code=args.at(-1);
  output=code==='devicePixelRatio'?readFileSync('scale','utf8'):code.includes('document.compatMode')?
    '"CSS1Compat"':JSON.stringify({browser:'test',checks:[['rect',1]]});
}
if(action==='eval'&&args.at(-1).includes('new ResizeObserver'))writeFileSync('boxes-'+id,output);
log(['done',action,id]);
process.stdout.write(output);`;
}

async function collect(t,entry,mode,signal){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-blank-'));
  const file=name=>join(cwd,name);
  const has=name=>existsSync(file(name));
  const read=name=>readFileSync(file(name),'utf8');
  const log=()=>has('log')?read('log').trim().split('\n').map(row=>JSON.parse(row)):[];
  const other=live?sessions():['default','dom-other'];
  const dom=entry==='dom',observing=entry==='observers',mixed=entry==='mixed';
  const preload=[];
  if(mode==='collision'){
    const fixed='11111111-2222-4333-8444-555555555555';
    other.push('dom-'+fixed);
    writeFileSync(file('fixed.cjs'),"require('node:crypto').randomUUID=()=>"+JSON.stringify(fixed)+
      ";require('node:module').syncBuiltinESMExports();");
    preload.push('--require',file('fixed.cjs'));
  }
  // DOM과 크기 관찰 기준 뒤에는 앱 빌드로 넘어가지 않도록 경계에서 멈춘다.
  const scripts=new URL('../scripts/',import.meta.url);
  const script='check-'+(observing?'click':entry)+'.mjs';
  const original=new URL(script,scripts);
  const args=['result'];
  let target=fileURLToPath(original);
  if(mixed){
    args.push('unused','emulator-5586','11111111-1111-1111-1111-111111111111');
    // 실제 기기 대신 모바일 입구에서 멈추고 두 번째 세션 종료 시점을 본다.
    mkdirSync(file('platform-tools'));
    writeFileSync(file('platform-tools/adb'),`#!${process.execPath}
      require('node:fs').writeFileSync('boundary','');process.exit(71);`,{mode:0o700});
  }
  if(dom||observing){
    mkdirSync(file('scripts'));
    mkdirSync(file('src'));
    target=file('scripts/'+script);
    copyFileSync(original,target);
    for(const name of [observing?'observers':'dom','record-host.mjs','blank-browser.mjs','../src/common.mjs','../src/graph-files.mjs']){
      symlinkSync(fileURLToPath(new URL(name,scripts)),file('scripts/'+name));
    }
    writeFileSync(file('src/main.mjs'),"console.error('build boundary');process.exit(70);");
    args.push('emulator-5586','11111111-1111-1111-1111-111111111111','test','vite',observing?'observers':'layout');
  }
  writeFileSync(file('record.cjs'),recorder(mode,other),{mode:0o700});
  const child=spawn(process.execPath,[...preload,target,...args],{cwd,env:{...process.env,
    ...(mixed?{ANDROID_SDK_ROOT:cwd}:{}),SPINON_SIM_DEVICE_SET:cwd,AGENT_BROWSER_BIN:file('record.cjs')}});
  const done=once(child,'exit');
  let stderr='';
  child.stderr.on('data',data=>stderr+=data);
  const alive=()=>child.exitCode===null&&child.signalCode===null;
  t.after(async()=>{
    if(!has('release'))writeFileSync(file('release'),'');
    if(alive())child.kill('SIGTERM');
    await done;
    if(live){
      const mine=log().filter(([action,id])=>action==='open'&&!other.includes(id)).map(row=>row[1]);
      for(const id of mine)if(sessions().includes(id))real('--session',id,'close');
      assert.deepEqual(sessions().filter(id=>mine.includes(id)),[]);
    }
    rmSync(cwd,{recursive:true,force:true});
  });
  if(signal){
    for(let i=0;i<900&&alive()&&!has('ready');i++)await wait(25);
    assert.ok(has('ready'),stderr);
    assert.ok(child.kill(signal));
    await wait(100);
    writeFileSync(file('release'),'');
  }
  const [code,reason]=await done;
  const rows=log();
  const actions=rows.filter(([name])=>name!=='list'&&name!=='done');
  const opens=actions.filter(([act])=>act==='open');
  const closes=actions.filter(([act])=>act==='close');
  const ids=opens.map(row=>row[1]);
  const remaining=live?ids.filter(id=>sessions().includes(id)):has('owned')?[read('owned')]:[];
  const saved=has('result/'+(dom?'chrome':mixed?'chrome-1':'first')+'.json');
  console.log(JSON.stringify({entry,mode,code,reason,actions:actions.map(row=>row[0]),remaining:remaining.length,saved}));
  assert.deepEqual(remaining,[]);
  if(mixed)assert.equal(has('boundary'),mode==='normal',stderr);
  if(mode==='bad-list'||mode==='collision'){
    assert.notEqual(code,0);
    assert.deepEqual(actions,[]);
    assert.match(stderr,mode==='collision'?/사용 중인 브라우저/:/목록/);
    return;
  }
  assert.deepEqual(closes.map(row=>row[1]),mode==='retry'?[ids[0],...ids]:ids);
  assert.equal(new Set(ids).size,ids.length);
  for(const [index,id] of ids.entries()){
    assert.ok(!other.includes(id));
    const last=rows.findLastIndex(([a,b])=>a==='close'&&b===id);
    const next=ids[index+1]?rows.findIndex(([a,b])=>a==='open'&&b===ids[index+1]):rows.length;
    assert.ok(last<next&&rows.slice(last+1,next).some(([a,list])=>a==='list'&&!list.includes(id)));
  }
  if(signal){
    assert.deepEqual([code,reason],[null,signal],stderr);
    assert.deepEqual(actions.map(row=>row[0]),mode==='open'?['open','close']:
      mode==='eval'||mixed?['open','eval','close']:observing?['open','eval','eval','close']:
      ['open','eval','eval','eval','close']);
    const finished=rows.findIndex(([a,b,id])=>a==='done'&&b===mode&&id===ids[0]);
    assert.ok(finished>=0);
    if(mode!=='close')assert.ok(finished<rows.findIndex(([a])=>a==='close'));
    assert.equal(saved,false);
    assert.doesNotMatch(stderr,/build boundary/);
  }else if(mode==='double'){
    assert.notEqual(code,0);
    assert.match(stderr,/evaluation failed/);
    assert.match(stderr,/close failed/);
  }else{
    assert.equal(code,1);
    if(mixed){
      assert.equal(ids.length,2);
      assert.match(stderr,/platform-tools\/adb/);
      const dir=new URL('../../../spec/internal/evidence/s08-ui-2026-12-28/empty/',import.meta.url);
      for(const name of ['chrome-1.json','chrome-2.json']){
        const {checks,revisions}=JSON.parse(read('result/'+name));
        const expected=JSON.parse(readFileSync(new URL(name,dir)));
        assert.deepEqual(checks,expected.checks);
        assert.deepEqual(revisions,expected.revisions);
      }
      assert.equal(read('result/case.js'),readFileSync(new URL('case.js',dir),'utf8'));
      return;
    }
    assert.match(stderr,/build boundary/);
    assert.deepEqual(opens.map(row=>row[2]),[1,2.625,3]);
    if(observing){
      if(live)for(const [i,platform] of ['web','android','ios'].entries()){
        const actual=JSON.parse(read('boxes-'+ids[i]));
        assert.match(actual.version,/HeadlessChrome\/159\./);
        const base='../../../spec/internal/evidence/j12-observers-2026-12-28/';
        for(const bundler of ['vite','rspack']){
          const ref=new URL(base+bundler+'/'+platform+'.json',import.meta.url);
          const {reference}=JSON.parse(readFileSync(ref));
          assert.equal(actual.scale,reference.scale);
          assert.deepEqual(actual.boxes,reference.boxes);
        }
        console.log(JSON.stringify({platform,scale:actual.scale,boxes:actual.boxes}));
      }
      return;
    }
    for(const scale of [1,2.625,3]){
      assert.equal(JSON.parse(read('result/chrome'+(scale===1?'':'-'+scale)+'.json')).scale,scale);
    }
  }
}

if(live)test('mixed 두 독립 문서의 종료와 트리를 검증한다',t=>collect(t,'mixed','normal'));
test('mixed 종료 중 신호를 보존한다',t=>collect(t,'mixed','close','SIGHUP'));
if(!live)test('mixed 관찰과 종료의 동시 오류를 보존한다',t=>collect(t,'mixed','double'));
for(const entry of ['dom','css-diagnostics','observers','mixed']){
  for(const [stage,signal] of [['open','SIGTERM'],['eval','SIGINT']]){
    test(entry+' '+stage+' 도중 중단하면 반환 뒤 전용 세션만 종료한다',t=>collect(t,entry,stage,signal));
  }
}
test('크기 관찰도 배율별로 종료를 확인한 뒤 다음 기준을 연다',t=>collect(t,'observers','normal'));
test('배율마다 별도 세션을 쓰고 종료를 확인한 다음 기준을 연다',t=>collect(t,'dom','normal'));
if(!live){
  test('크기 관찰 종료 중 신호를 보존한다',t=>collect(t,'observers','close','SIGHUP'));
  for(const mode of ['double','bad-list','retry']){
    test('크기 관찰 기준 실패와 남은 세션을 구분한다 '+mode,t=>collect(t,'observers',mode));
  }
}
if(!live)test('종료 응답을 기다릴 때 보낸 신호도 보존한다',t=>collect(t,'dom','close','SIGHUP'));
if(!live)for(const mode of ['double','bad-list','collision','retry']){
  test('조회와 종료 오류, 목록 오류, 남은 세션의 재시도를 구분한다 '+mode,t=>collect(t,'dom',mode));
}
