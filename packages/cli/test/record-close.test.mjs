// CI에서는 명령 기록기를 사용한다. --chrome을 직접 지정하면 실제 세션을 관찰한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const real=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:15000});
const sessions=()=>JSON.parse(real('session','list','--json')).data.sessions;
const host=new URL('../scripts/record-host.mjs',import.meta.url).href;
const driver=`
import crypto from 'node:crypto';
import {syncBuiltinESMExports} from 'node:module';
import {existsSync} from 'node:fs';
import {setTimeout as wait} from 'node:timers/promises';
import {mkdirSync,writeFileSync} from 'node:fs';
const kind=process.argv[2];
if(kind==='collision'){
  crypto.randomUUID=()=>'other';
  syncBuiltinESMExports();
}
const {browser}=await import('${host}');
const page=()=>browser(k=>k==='app.js'?'':'<!doctype html><body>Spinon</body>');
const tab=await page();
const second=kind==='pair'?await page():null;
const signals=['SIGINT','SIGTERM','SIGHUP','exit'];
const counts=()=>signals.map(s=>process.listenerCount(s));
const before=counts();
try{
  if(kind!=='unused'){
    const launch=tab.start();
    if(kind==='cancel'){
      while(!existsSync('opening'))await wait(10);
      tab.close();
      writeFileSync('release','');
    }
    const info=await launch;
    if(second)await second.start();
    writeFileSync('ready',JSON.stringify(info));
    if(kind==='write'){mkdirSync('result');writeFileSync('result','x');}
    if(['SIGINT','SIGTERM','SIGHUP','pair'].includes(kind))await new Promise(()=>{});
    if(kind==='exit')process.exit(8);
  }
}finally{
  tab.close();
  if(kind==='repeat')tab.close();
  if(second)second.close();
}
if(String(before)!==String(counts()))throw Error('종료 처리기가 남았습니다');
`;

// 별도 실행 파일이므로 수집기가 전달한 인자와 요청 순서를 직접 기록할 수 있다.
function wrapper(kind){
  return `#!${process.execPath}
const {appendFileSync,existsSync,readFileSync,writeFileSync,unlinkSync}=require('node:fs');
const args=process.argv.slice(2),kind=${JSON.stringify(kind)};
const [option,name,command]=args;
appendFileSync('actions',JSON.stringify(args)+'\\n');
if(command==='close'&&kind==='retry'&&!existsSync('ignored')){
  writeFileSync('ignored',name);
  process.exit(0);
}
if(${live}){
  const {spawnSync}=require('node:child_process');
  const result=spawnSync(${JSON.stringify(bin)},args,{stdio:'inherit',timeout:15000});
  process.exit(result.status??9);
}
const list=()=>JSON.parse(readFileSync('sessions','utf8'));
const save=names=>writeFileSync('sessions',JSON.stringify(names));
if(option==='session'){
  if(kind==='bad-list'||(kind==='bad-after'&&existsSync('finished')))console.log('{}');
  else console.log(JSON.stringify({success:true,data:{sessions:list()}}));
  if(existsSync('delayed')){
    save(list().filter(x=>x!==readFileSync('delayed','utf8')));
    unlinkSync('delayed');
  }
}else if(command==='open'){
  if(kind==='opening'||kind==='cancel'){
    writeFileSync('opening','');
    const until=Date.now()+5000;
    while(!existsSync('release')&&Date.now()<until)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  }
  save([...list(),name]);
  if(kind==='open')process.exit(11);
}else if(command==='eval'){
  console.log(JSON.stringify({version:'stub'}));
}else if(command==='close'){
  const first=!existsSync('finished');
  writeFileSync('finished','');
  if(kind==='close'||(kind==='recover'&&first))process.exit(12);
  if(kind==='gone'){
    save(list().filter(x=>x!==name));
    process.exit(12);
  }
  if(kind==='delay')writeFileSync('delayed',name);
  else if(kind!=='stuck')save(list().filter(x=>x!==name));
}else process.exit(13);
`;
}

const cases=live?['normal','write','SIGINT','SIGTERM','retry']:
  ['unused','collision','normal','open','cancel','write','bad-after','repeat','delay','retry','recover','gone','stuck','bad-list','close','exit',
    'SIGINT','SIGTERM','SIGHUP','opening','pair'];
for(const kind of cases)test('공통 웹 수집기 종료 · '+kind,async t=>{
  const cwd=mkdtempSync(join(tmpdir(),'spinon-web-exit-'));
  const write=(name,data)=>writeFileSync(join(cwd,name),data,{mode:0o700});
  const read=name=>readFileSync(join(cwd,name),'utf8');
  const present=name=>existsSync(join(cwd,name));
  const actions=()=>read('actions').trim().split('\n').filter(Boolean).map(s=>JSON.parse(s));
  const open=()=>actions().filter(a=>a[0]==='--session'&&a[2]==='open');
  const existing=live?sessions():['spinon-record-other','default'];
  write('sessions',JSON.stringify(existing));
  write('actions','');
  write('agent.cjs',wrapper(kind));
  write('driver.mjs',driver);
  const names=()=>open().map(a=>a[1]).filter(name=>
    /^spinon-record-[a-f0-9-]{36}$/.test(name)&&!existing.includes(name));
  const child=spawn(process.execPath,['driver.mjs',kind],{
    cwd,env:{...process.env,AGENT_BROWSER_BIN:join(cwd,'agent.cjs')},stdio:['ignore','ignore','pipe']});
  const done=once(child,'close');
  let errors='',ended=false;
  child.stderr.on('data',d=>{errors+=d;});
  child.once('exit',()=>{ended=true;});
  const timer=setTimeout(()=>child.kill('SIGKILL'),35000);
  const signal=kind==='pair'||kind==='opening'?'SIGTERM':kind.startsWith('SIG')?kind:null;
  try{
    if(signal){
      const flag=kind==='opening'?'opening':'ready';
      for(let i=0;i<1000&&!present(flag)&&!ended;i++)await sleep(20);
      assert.ok(present(flag)&&!ended,errors);
      if(live)assert.ok(sessions().includes(names()[0]));
      assert.ok(child.kill(signal));
      if(kind==='opening'){await sleep(100);write('release','');}
    }
    const [code,stop]=await done;
    const commands=actions().filter(a=>a[0]==='--session');
    const closed=commands.filter(a=>a[2]==='close');
    const after=live?sessions():JSON.parse(read('sessions'));
    const left=names().filter(n=>after.includes(n));
    const lists=actions().filter(a=>a[0]==='session');
    const failed=['open','close','recover','gone','stuck','bad-list','bad-after','collision','cancel','write'].includes(kind);
    t.diagnostic(JSON.stringify({kind,code,stop,opened:open().length,closed:closed.length,
      checks:lists.length,left:left.length,version:present('ready')?JSON.parse(read('ready')).version:null}));
    assert.equal(stop,signal,errors);
    assert.equal(code,signal?null:failed?1:kind==='exit'?8:0,errors);
    if(kind==='write')assert.match(errors,/EISDIR/);
    if(kind==='open')assert.match(errors,/ open http/);
    if(['close','recover','gone'].includes(kind))assert.match(errors,/ close/);
    if(kind==='stuck')assert.match(errors,/세션이 남아/);
    if(['bad-list','bad-after'].includes(kind))assert.match(errors,/세션 목록/);
    if(kind==='collision')assert.match(errors,/사용 중인 브라우저/);
    const expected=['unused','bad-list','collision'].includes(kind)?0:kind==='pair'?2:1;
    assert.equal(names().length,expected);
    assert.equal(new Set(names()).size,expected);
    const retry=['retry','recover','stuck','close'].includes(kind);
    assert.deepEqual(closed.map(a=>a[1]).sort(),(retry?[...names(),...names()]:names()).sort());
    if(retry){
      const first=actions().findIndex(a=>a[2]==='close');
      const second=actions().findLastIndex(a=>a[2]==='close');
      assert.ok(actions().slice(first+1,second).some(a=>a[0]==='session'));
    }
    assert.equal(commands.length+lists.length,actions().length);
    for(const a of lists)assert.deepEqual(a,['session','list','--json']);
    for(const a of commands){
      assert.ok(names().includes(a[1]));
      if(a[2]==='close')assert.equal(a.length,3);
    }
    if(expected&&kind!=='close')assert.ok(lists.length>=2);
    assert.equal(left.length,['close','stuck'].includes(kind)?1:0);
    if(!live)assert.deepEqual(after.filter(n=>!names().includes(n)),existing);
    if(['opening','cancel'].includes(kind))assert.equal(commands.some(a=>a[2]==='eval'),false);
    if(live){
      assert.match(JSON.parse(read('ready')).version,/Chrome\//);
      await assert.rejects(fetch(open()[0][3],{signal:AbortSignal.timeout(2000)}),
        error=>error.cause?.code==='ECONNREFUSED');
    }
  }finally{
    clearTimeout(timer);
    if(!ended){child.kill('SIGKILL');await done;}
    if(live)for(const name of names()){
      // 앞서 확인한 실패를 성공으로 바꾸지 않는다. 이 실행에서 연 세션만 따로 정리한다.
      for(let i=0;i<25&&sessions().includes(name);i++)await sleep(100);
      if(sessions().includes(name)){
        t.diagnostic('외부 정리 필요');
        real('--session',name,'close');
        for(let i=0;i<25&&sessions().includes(name);i++)await sleep(100);
        assert.ok(!sessions().includes(name));
      }
    }
    rmSync(cwd,{recursive:true,force:true});
  }
});
