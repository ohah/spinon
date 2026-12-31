// 중단은 검사 프로세스에만 보낸다. 개발 서버와 브라우저는 이번 검사 전용 대역이다.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const script=fileURLToPath(new URL('../scripts/guard/dev.mjs',import.meta.url));
const entry=new URL('../scripts/gesture/',import.meta.url);
const server=`
import {writeFileSync,existsSync} from 'node:fs';
import {setTimeout as wait} from 'node:timers/promises';
process.on('SIGTERM',()=>{writeFileSync('stopped','');process.exit(0);});
writeFileSync('server',String(process.pid));
if(!existsSync('silent'))console.log(JSON.stringify({data:{type:'ready',url:'http://127.0.0.1:8000/'}}));
for(let i=0;i<500&&!existsSync('stop');i++)await wait(20);
`;
const agent=`#!`+process.execPath+`
const fs=require('node:fs');
const args=process.argv.slice(2), command=args[0]==='session'?'list':
  args[2]==='--executable-path'?args[4]:args[2];
const mode=fs.readFileSync('mode','utf8');
const log=stage=>fs.appendFileSync('log',JSON.stringify([stage,command,args])+'\\n');
log('start');
if(command==='list'){
  if(mode==='bad-list')console.log('wrong');
  else console.log(JSON.stringify({success:true,data:{sessions:['other',
    ...(fs.existsSync('active')?[fs.readFileSync('active','utf8')]:[])]}}));
}
if(command==='open')fs.writeFileSync('active',args[1]);
if(command==='close')fs.rmSync('active',{force:true});
if(command==='snapshot')console.log('missing button');
if(mode===command)setTimeout(()=>log('done'),350);else log('done');
if((mode==='open-error'&&command==='open')||(mode==='double'&&['wait','close'].includes(command))){
  throw Error(command+' failed');
}
`;

async function exercise(t,mode,signal){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-tap-close-'));
  const file=name=>join(cwd,name);
  const has=name=>existsSync(file(name));
  const read=name=>readFileSync(file(name),'utf8');
  const log=()=>has('log')?read('log').trim().split('\n').map(s=>JSON.parse(s)):[];
  t.after(()=>rmSync(cwd,{recursive:true,force:true}));
  mkdirSync(file('packages/cli/src'),{recursive:true});
  cpSync(entry,file('packages/cli/scripts/gesture'),{recursive:true});
  writeFileSync(file('packages/cli/src/main.mjs'),server);
  writeFileSync(file('mode'),mode);
  if(mode==='server')writeFileSync(file('silent'),'');
  writeFileSync(file('agent-browser'),agent,{mode:0o700});
  const proc=spawn(process.execPath,[script,'/Chrome Test','out'],{
    cwd,env:{...process.env,PATH:cwd+':'+process.env.PATH,AGENT_BROWSER_BIN:file('agent-browser')},
    stdio:['ignore','ignore','pipe'],
  });
  const finished=once(proc,'exit');
  const closed=once(proc,'close');
  let stderr='';
  proc.stderr.on('data',data=>{stderr+=data;});
  try{
    if(signal){
      const ready=()=>mode==='server'?has('server'):log().some(r=>r[1]===mode);
      for(let i=0;i<600&&!ready()&&proc.exitCode===null;i++)await sleep(10);
      assert.ok(ready(),stderr);
      proc.kill(signal);
    }
    const [code,reason]=await finished;
    if(signal)assert.equal(reason,signal,stderr);
    else assert.equal(code,1,stderr);
    if(mode==='bad-list'){
      assert.ok(!has('server'));
      assert.deepEqual(log().map(r=>r[1]),['list','list']);
      return;
    }
    assert.deepEqual([has('stopped'),has('active')],[true,false],'서버 종료와 세션 잔류 여부');
    const steps=log().filter(r=>r[0]==='done');
    const commands=steps.filter(r=>r[1]!=='list').map(r=>r[2]);
    if(mode==='server'){assert.deepEqual(commands,[]);return;}
    assert.equal(commands[0][0],'--session');
    assert.match(commands[0][1],/^spinon-buttons-[a-f0-9-]+$/);
    assert.deepEqual(commands[0].slice(2),['--executable-path','/Chrome Test','open','http://127.0.0.1:8000/']);
    assert.equal(new Set(commands.map(args=>args[1])).size,1);
    assert.deepEqual(commands.at(-1).slice(2),['close']);
    assert.equal(commands.filter(args=>args[2]==='close').length,1);
    assert.equal(steps.at(-1)[1],'list');
    if(mode==='open'||mode==='open-error')assert.equal(commands.length,2);
    if(mode==='double'){
      assert.match(stderr,/wait failed/);
      assert.match(stderr,/close failed/);
    }
  }finally{
    if(proc.exitCode===null&&proc.signalCode===null)proc.kill('SIGKILL');
    // 이전 수집기가 신호를 전달하지 않아도 대역은 스스로 끝나야 한다.
    writeFileSync(file('stop'),'');
    await closed;
  }
}
for(const [mode,signal] of [['server','SIGTERM'],['open','SIGINT'],['snapshot','SIGHUP'],['close','SIGTERM'],
  ['open-error'],['double'],['bad-list']]){
  test('버튼 개발 검사 종료 '+mode,{timeout:20000},t=>exercise(t,mode,signal));
}
