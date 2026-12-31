// 첫 프레임을 보류한 로컬 서버로 수집기의 종료 경로를 검사한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const real=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:20000});
const sessions=()=>JSON.parse(real('session','list','--json')).data.sessions;
const server=`
import {existsSync,mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
const emit=data=>console.log(JSON.stringify({data}));
if(process.argv[2]==='create'){
  const dir=process.argv[3];
  mkdirSync(dir);
  writeFileSync(dir+'/App.vue','');
  emit({entry:'App.vue'});
  process.exit(0);
}
if(process.argv[2]!=='dev'||!process.argv.includes('web'))process.exit(2);
const stop=reason=>{writeFileSync('stopped',reason);process.exit(0);};
process.once('SIGINT',()=>stop('SIGINT'));
setInterval(()=>{if(existsSync('cleanup'))stop('cleanup');},50);
setTimeout(()=>stop('timeout'),40000);
const app=createServer((req,res)=>res.end('<!doctype html><button>Spinon</button>'));
app.listen(0,'127.0.0.1',()=>{
  const url='http://127.0.0.1:'+app.address().port+'/';
  writeFileSync('url',url);
  if(process.env.STAGE==='before')return;
  emit({type:'built',generation:1,bundler:'vite'});
  emit({type:'ready',generation:1,url});
});
`;
const agent=`#!${process.execPath}
const {appendFileSync,existsSync,writeFileSync}=require('node:fs');
const args=process.argv.slice(2);
appendFileSync('actions',JSON.stringify(args)+'\\n');
if(${live}){
  const {spawnSync}=require('node:child_process');
  const r=spawnSync(${JSON.stringify(bin)},args,{stdio:'inherit',timeout:20000});
  if(r.status!==0)process.exit(r.status??9);
}
if(args[2]==='open'){
  writeFileSync('opened','');
  if(existsSync('hold')){
    const deadline=Date.now()+5000;
    while(!existsSync('release')&&Date.now()<deadline)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,15);
  }
}
`;

const scenarios=live?[['opened','SIGINT'],['opening','SIGTERM']]:
  [['before','SIGTERM'],['opening','SIGINT'],['opened','SIGHUP'],['opened','SIGTERM']];

for(const name of ['check-hot','check-framework-dev'])for(const [stage,signal] of scenarios){
  test('개발 검사 종료 · '+[name,stage,signal].join(' '),async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-dev-interrupt-'));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    const has=f=>existsSync(join(root,f));
    const put=(f,data)=>writeFileSync(join(root,f),data,{mode:0o700});
    const read=f=>readFileSync(join(root,f),'utf8');
    const copy=path=>cpSync(new URL('../'+path,import.meta.url),join(root,path),{recursive:true});
    for(const dir of ['scripts','src'])mkdirSync(join(root,dir));
    copy('scripts/'+name+'.mjs');
    copy('scripts/dev-interrupt.mjs');
    if(name==='check-hot')copy('examples/hot');
    put('scripts/record-host.mjs','export function mobileInput(){throw Error("모바일 실행");}');
    put('src/main.mjs',server);
    put('agent.cjs',agent);
    put('actions','');
    if(stage==='opening')put('hold','');
    const before=live?sessions():[];
    const env={...process.env,STAGE:stage,SPINON_SIM_DEVICE_SET:root,AGENT_BROWSER_BIN:join(root,'agent.cjs')};
    const child=spawn(process.execPath,['scripts/'+name+'.mjs','out','emulator-5554',
      '00000000-0000-0000-0000-000000000000','unused'],{cwd:root,env,stdio:['ignore','ignore','pipe']});
    let errors='',ended=false;
    child.stderr.on('data',b=>{errors+=b;});
    const exit=once(child,'close').then(result=>{ended=true;return result;});
    const timer=setTimeout(()=>child.kill('SIGKILL'),35000);
    const actions=()=>read('actions').split('\n').filter(Boolean).map(s=>JSON.parse(s));
    const owned=()=>actions().filter(([flag,n,cmd])=>flag==='--session'&&cmd==='open'&&
      /^spinon-(hot|dev)-[a-f0-9-]{36}$/.test(n)&&!before.includes(n)).map(a=>a[1]);
    async function wait(condition,ms){
      const end=Date.now()+ms;
      while(!condition()&&Date.now()<end)await sleep(25);
      return condition();
    }
    try{
      assert.ok(await wait(()=>ended||has(stage==='before'?'url':'opened'),25000));
      if(stage==='opened')await sleep(180);
      let version=null;
      if(live){
        const [id]=owned();
        assert.ok(id&&sessions().includes(id));
        const page=JSON.parse(real('--session',id,'eval',
          '({userAgent:navigator.userAgent,button:document.querySelector("button")?.textContent})'));
        assert.equal(page.button,'Spinon');
        version=page.userAgent.match(/Chrome\/[0-9.]+/)?.[0];
        assert.ok(version);
      }
      assert.ok(child.kill(signal),errors);
      if(stage==='opening'){await sleep(100);put('release','');}
      const [code,stop]=await exit;
      const stopped=await wait(()=>has('stopped'),1200)?read('stopped'):null;
      const commands=actions().map(a=>a[2]),names=owned();
      const closed=actions().filter(a=>a[2]==='close');
      const gone=()=>!names.some(n=>sessions().includes(n));
      const absent=live?await wait(gone,3500):null;
      t.diagnostic(JSON.stringify({name,stage,signal,code,stop,stopped,commands,absent,version}));
      assert.equal(stop,signal,errors);
      assert.equal(stopped,'SIGINT',errors);
      assert.equal(names.length,stage==='before'?0:1);
      assert.deepEqual(closed,names.map(n=>['--session',n,'close']));
      for(const [flag,n] of actions()){
        assert.equal(flag,'--session');
        assert.equal(n,names[0]);
      }
      if(live){
        assert.ok(absent);
        await assert.rejects(fetch(read('url'),{signal:AbortSignal.timeout(2000)}),
          error=>error.cause?.code==='ECONNREFUSED');
      }
    }finally{
      clearTimeout(timer);
      if(!ended){child.kill('SIGKILL');await exit;}
      if(!has('stopped')){
        put('cleanup','');
        await wait(()=>has('stopped'),1500);
      }
      if(live)for(const n of owned())if(sessions().includes(n)){
        t.diagnostic('시험 도구에서 남은 세션 정리');
        real('--session',n,'close');
        assert.ok(await wait(()=>!sessions().includes(n),3500));
      }
    }
  });
}
