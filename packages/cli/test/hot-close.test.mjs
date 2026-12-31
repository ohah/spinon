import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';

// 수집기의 실제 명령 경로를 거친다. 웹 검사 이후의 모바일 실행은 허용하지 않는다.
const server=`
import {writeFileSync} from 'node:fs';
const stop=reason=>{writeFileSync('stopped',reason);process.exit(0);};
if(!process.argv.includes('web'))process.exit(2);
if(process.env.CASE==='before')stop('before');
process.once('SIGINT',()=>stop('SIGINT'));
setTimeout(()=>stop('fallback'),5000);
console.log(JSON.stringify({data:{type:'ready',generation:1,url:'http://127.0.0.1/'}}));
`;
const agent=`#!${process.execPath}
const {appendFileSync,mkdirSync,readFileSync}=require('node:fs');
const mode=readFileSync('case','utf8');
const args=process.argv.slice(2);
appendFileSync('actions',JSON.stringify(args)+'\\n');
if(['save','both'].includes(mode)&&args[2]==='open')mkdirSync('run/web.json');
if(mode==='open'&&args[2]==='open')process.exit(11);
if(args[2]==='wait')process.exit(12);
if(['close','both'].includes(mode)&&args[2]==='close')process.exit(13);
`;

for(const kind of ['before','open','wait','save','close','both']){
  test('모듈 교체 검사 중단 후 세션과 서버 정리 · '+kind,async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-hot-close-'));
    t.after(()=>rmSync(root,{force:true,recursive:true}));
    const put=(path,text)=>writeFileSync(join(root,path),text,{mode:0o700});
    for(const dir of ['scripts','src'])mkdirSync(join(root,dir));
    for(const file of ['check-hot.mjs','dev-interrupt.mjs']){
      cpSync(new URL('../scripts/'+file,import.meta.url),join(root,'scripts',file));
    }
    cpSync(new URL('../examples/hot/',import.meta.url),join(root,'examples/hot'),{recursive:true});
    put('scripts/record-host.mjs','export function mobileInput(){throw Error("모바일 실행");}');
    put('src/main.mjs',server);
    put('agent.cjs',agent);
    put('case',kind);
    put('actions','');
    const env={...process.env,CASE:kind,SPINON_SIM_DEVICE_SET:root,AGENT_BROWSER_BIN:join(root,'agent.cjs')};
    const result=await new Promise(resolve=>execFile(process.execPath,['scripts/check-hot.mjs','run',
      'emulator-5554','00000000-0000-0000-0000-000000000000','unused'],{cwd:root,env,timeout:12000},
      (error,stdout,stderr)=>resolve({error,stderr})));
    // 실패한 수집기가 자식을 남겼다면 시험 서버의 자체 종료까지 기다린다.
    for(let i=0;i<120&&!existsSync(join(root,'stopped'));i++)await sleep(50);
    const read=name=>readFileSync(join(root,name),'utf8');
    const stopped=read('stopped');
    const actions=read('actions').trim().split('\n').filter(Boolean).map(s=>JSON.parse(s));
    const commands=actions.map(a=>a[2]);
    t.diagnostic(JSON.stringify({kind,stopped,commands,exit:result.error?.code,writeError:result.stderr.includes('EISDIR')}));
    assert.equal(result.error?.code,1);
    assert.equal(stopped,kind==='before'?'before':'SIGINT');
    assert.deepEqual(commands,kind==='before'?[]:kind==='open'?['open','close']:['open','wait','close']);
    for(const [option,name,command,...extra] of actions){
      assert.equal(option,'--session');
      assert.match(name,/^spinon-hot-[a-f0-9-]{36}$/);
      assert.equal(name,actions[0][1]);
      if(command==='close')assert.deepEqual(extra,[]);
    }
    if(kind==='save'||kind==='both')assert.match(result.stderr,/EISDIR/);
    else{
      assert.equal(JSON.parse(read('run/web.json')).platform,'web');
      assert.match(result.stderr,kind==='before'?/web ready/:new RegExp(' '+kind+'( |\\n)'));
    }
    if(kind==='both'){
      assert.match(result.stderr,/ wait button/);
      assert.match(result.stderr,/ close\n/);
    }
  });
}
