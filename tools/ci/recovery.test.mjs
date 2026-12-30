import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {parse} from './devices.mjs';
import {collectRecovery,recoveryReport} from './recovery.mjs';
import {recoveryPixels,verifyScreens} from './recovery-screens.mjs';
import screens from './recovery-screens.json' with {type:'json'};

const cli=fileURLToPath(new URL('devices.mjs',import.meta.url));
const evidence=fileURLToPath(new URL('../../spec/internal/evidence/',import.meta.url));
const sources={limit:join(evidence,'d04-preview-limit-2026-12-29'),staging:join(evidence,'d04-staging-limit-2026-12-30')};
const devices={android:'emulator-5584',ios:'11111111-2222-3333-4444-555555555555',socket:'idb.sock'};
const args=['--recovery','run',devices.android,devices.ios,devices.socket];
const read=path=>readFileSync(path,'utf8');

function folders(t){
  const dir=mkdtempSync(join(tmpdir(),'spinon-recovery-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const work=join(dir,'build'),records=join(dir,'records');
  mkdirSync(work);
  mkdirSync(records);
  return {dir,work,records};
}

// 이전 앱 자료를 쓴다. 새 실행에서만 필요한 기기 호출과 설치물 열기만 대체한다.
function capture({work,records},fail=''){
  const seen=[];
  function run(script,argv,capture){
    const [dest,...rest]=argv;
    if(script==='check-ota-app.mjs'){
      const [android,ios,socket,bundler,profile]=rest;
      assert.deepEqual({android,ios,socket},devices);
      assert.equal(dest,join(work,profile,bundler));
      assert.equal(existsSync(dest),false);
      seen.push(profile+'-'+bundler);
      if(fail===profile)throw Error('수집 실패');
      cpSync(join(sources[profile],bundler),dest,{recursive:true});
      if(profile==='limit')for(const platform of ['android','ios']){
        const folder=join(dest,platform);
        const data=JSON.parse(read(join(folder,'result.json')));
        const id=fail==='identity'&&platform==='ios'?'dev.spinon.preview.p0000000000000000':data.device.app;
        mkdirSync(join(folder,'A'));
        writeFileSync(join(folder,'A','preview.json'),JSON.stringify({
          id,app:platform==='ios'?'Spinon.app':'Spinon.apk',dev:false
        }));
      }
      writeFileSync(join(dest,'android','policy.json'),'보관 금지');
      writeFileSync(join(dest,'ios','B.spu'),'보관 금지');
    }else if(script==='verify-ota-limit.mjs'){
      assert.deepEqual(argv,[join(work,'limit'),'--binaries']);
      assert.ok(capture);
      seen.push('binary');
      if(fail==='binary')throw Error('설치물 검사 실패');
      return read(join(sources.limit,'binaries.jsonl'));
    }else{
      assert.equal(script,'verify-ota-staging.mjs');
      assert.deepEqual(argv,[join(records,'staging'),'--record',join(work,'staging')]);
      seen.push('record');
      if(fail==='record')throw Error('기록 실패');
      for(const name of ['vite','rspack'])cpSync(join(sources.staging,name),join(dest,name),{recursive:true});
    }
  }
  const invoke=()=>collectRecovery(work,records,devices,run);
  if(fail)assert.throws(invoke,AggregateError);
  else invoke();
  return seen;
}

test('복구 수집은 전용 기기만 받고 재검사는 기기 인자를 거절한다',()=>{
  assert.equal(parse(args).recovery,true);
  assert.equal(parse(args).live,true);
  const old=parse(['--verify-recovery','saved']);
  assert.equal(old.live,false);
  assert.equal(old.recovery,true);
  for(const invalid of [args.slice(0,-1),[...args,'extra'],args.with(2,'physical'),args.with(3,'booted'),
    args.with(4,' '),['--verify-recovery','saved','emulator-5584']])assert.throws(()=>parse(invalid));
});

for(const failure of ['limit','binary','identity','staging','record']){
  test('복구 수집 실패 시 독립된 다른 시험 기록 유지 · '+failure,t=>{
    const paths=folders(t);
    const seen=capture(paths,failure);
    const other=['limit','binary','identity'].includes(failure)?'staging':'limit';
    assert.ok(seen.includes(other+'-rspack'));
    assert.ok(existsSync(join(paths.records,other,'rspack','ios','result.json')));
    assert.ok(!existsSync(join(paths.dir,'summary.json')));
  });
}

test('기준은 이전 전송 한도 시험에서 서로 다른 화면 일곱 종류를 구분한다',()=>{
  const names=['builtin','builtin-tap','signed','signed-tap','pending','next','next-tap'];
  for(const platform of ['android','ios']){
    const folder=join(sources.limit,'vite',platform);
    const expected=Object.fromEntries(names.map(name=>
      [name,recoveryPixels(readFileSync(join(folder,name+'.png')),platform)]));
    assert.equal(new Set(Object.values(expected)).size,names.length);
    assert.deepEqual(screens[platform],expected);
  }
});

test('이전 두 화면은 원래 설치와 단계에서만 사용한다',()=>{
  const folder=join(sources.staging,'vite','android');
  const data=JSON.parse(read(join(folder,'result.json')));
  data.observations=data.observations.slice(0,2);
  verifyScreens(folder,'staging',data);
  assert.throws(()=>verifyScreens(folder,'limit',data),/화면 불일치/);
  const copy={...data,device:{...data.device,app:'dev.spinon.preview.p0000000000000000'}};
  assert.throws(()=>verifyScreens(folder,'staging',copy),/화면 불일치/);
  assert.throws(()=>verifyScreens(folder,'staging',{...data,platform:'ios'}),/복구 화면 크기/);
  assert.throws(()=>verifyScreens(folder,'staging',{...data,observations:[{name:'other'}]}),/알 수 없는 복구 단계/);
});

test('같은 설치를 다른 번들러의 실행으로 반복해서 쓰지 않는다',t=>{
  const paths=folders(t);
  capture(paths);
  const folder=join(paths.records,'limit');
  const source=JSON.parse(read(join(folder,'vite/android/result.json')));
  const file=join(folder,'rspack/android/result.json');
  const changed=JSON.parse(read(file));
  changed.device.app=source.device.app;
  writeFileSync(file,JSON.stringify(changed));
  assert.throws(()=>recoveryReport(paths.records,()=>{}),/앱 식별자 중복/);
});

test('상태가 맞아도 탭 전후나 다음 업데이트 화면과 그 지문을 함께 바꾼 기록은 거절한다',t=>{
  const paths=folders(t);
  capture(paths);
  const folder=join(paths.records,'limit','vite','android');
  const file=join(folder,'result.json');
  const source=read(file);
  for(const [name,other] of [['builtin','builtin-tap'],['signed','next'],['pending','signed'],['recover','builtin']]){
    const data=JSON.parse(source);
    const image=join(folder,name+'.png');
    const original=readFileSync(image);
    const replacement=readFileSync(join(folder,other+'.png'));
    const row=data.observations.find(item=>item.name===name);
    row.png=data.observations.find(item=>item.name===other).png;
    writeFileSync(image,replacement);
    writeFileSync(file,JSON.stringify(data));
    try{
      assert.throws(()=>recoveryReport(paths.records,(script,args)=>{
        const cli=fileURLToPath(new URL('../../packages/cli/scripts/'+script,import.meta.url));
        execFileSync(process.execPath,[cli,...args],{stdio:'pipe'});
      }),new RegExp('화면 불일치.*'+name));
    }finally{
      writeFileSync(image,original);
      writeFileSync(file,source);
    }
  }
});

test('기기 없이 두 한도의 원본 209개와 화면 192개를 대조하고 바뀐 자료를 거절한다',t=>{
  const paths=folders(t);
  const {dir,work,records}=paths;
  assert.deepEqual(capture(paths),['limit-vite','limit-rspack','binary','staging-vite','staging-rspack','record']);
  rmSync(work,{recursive:true});
  function replay(){
    return recoveryReport(records,(script,args,capture)=>{
      assert.match(script,/^verify-ota-(limit|staging)\.mjs$/);
      assert.equal(capture,true);
      assert.deepEqual(args,[join(records,script.includes('limit')?'limit':'staging')]);
      const file=fileURLToPath(new URL('../../packages/cli/scripts/'+script,import.meta.url));
      return execFileSync(process.execPath,[file,...args],{stdio:'pipe'});
    });
  }
  const summary=replay();
  assert.equal(summary.files,209);
  assert.equal(summary.updates.length,8);
  assert.equal(summary.updates.reduce((sum,row)=>sum+row.observations,0),192);
  assert.ok(summary.updates.every(row=>row.recoveries===3 && row.observations===(row.profile==='limit'?23:25)));
  const file=join(dir,'summary.json');
  writeFileSync(file,JSON.stringify(summary));
  const verify=()=>execFileSync(process.execPath,[cli,'--verify-recovery',dir],
    {encoding:'utf8',stdio:'pipe',env:{PATH:process.env.PATH}});
  assert.deepEqual(JSON.parse(verify().slice('보관본 대조 '.length)),summary);
  const before=read(file);
  const failedCheck=error=>error.status===1 && error.stderr.toString().includes('AssertionError');
  function change(path,edit,action=replay,expected=failedCheck){
    const original=readFileSync(path);
    try {
      writeFileSync(path,edit(original));
      assert.throws(action,expected);
    } finally {writeFileSync(path,original);}
  }
  change(join(records,'limit','vite','android','recover.png'),data=>data.subarray(0,-1));
  change(join(records,'limit','rspack','ios','result.json'),data=>{
    const result=JSON.parse(data);
    result.observations.find(row=>row.name==='recover').state.reports.reverse();
    return JSON.stringify(result);
  });
  change(join(records,'staging','vite','ios','B-manifest.json'),data=>data+' ');
  const binaries=join(records,'limit','binaries.jsonl');
  change(binaries,data=>data.toString().replace(/"policy":"[a-f0-9]+"/,'"policy":"bad"'),replay,assert.AssertionError);
  change(binaries,data=>data.toString().replace(/"policy":"[a-f0-9]+"/,'"policy":"'+'1'.repeat(64)+'"'),verify);
  change(file,()=>JSON.stringify({...summary,files:208}),verify);
  assert.equal(read(file),before);
  const extra=join(records,'limit','extra.md');
  writeFileSync(extra,'메모');
  assert.throws(replay,assert.AssertionError);
  rmSync(extra);
  const target=join(dir,'outside');
  writeFileSync(target,readFileSync(binaries));
  rmSync(binaries);
  symlinkSync(target,binaries);
  assert.throws(replay,/일반 파일/);
  const expected=JSON.parse(read(join(evidence,'d06-ota-recovery-2026-12-31','summary.json')));
  assert.deepEqual(summary,expected);
  t.diagnostic('보관본 209개, 화면 192개, 앱 8개, 복구 보고 24개 일치');
});
