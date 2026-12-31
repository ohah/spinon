// 명령 기록기만 사용한다. 번들러를 설치한 별도 실험은 --bundled로 실행한다.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as wait} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const entries = [
  ['web-reference', 'encoding'], ['run-frames-web'], ['counter-app/web', '.'],
  ['verify-timing', '--web-only'],
];
if (process.argv.includes('--bundled')) {
  entries.push(['run-session', 'web'], ['probe', 'web'], ['verify-module-web'],
    ['verify-cli-graph', '--web-only']);
}

function recorder(stop) {
  return `#!${process.execPath}
const fs=require('node:fs');
const args=process.argv.slice(2);
const log=entry=>fs.appendFileSync('calls',JSON.stringify(entry)+'\\n');
const owned=()=>fs.existsSync('owned')&&fs.readFileSync('owned','utf8');
const stop=${JSON.stringify(stop)};
if(args.join(' ')==='session list --json'){
  const sessions=['other'];
  if(owned())sessions.push(owned());
  log(['list',...sessions]);
  console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
const [flag,name,action]=args.filter(x=>x!=='--allow-file-access');
if(flag!=='--session'||!name||name==='other')throw Error('다른 세션');
if(action==='open'){
  if(owned())throw Error('중복 열기');
  fs.writeFileSync('owned',name);
}else if(owned()!==name)throw Error('다른 이름');
log([action,name]);
if(action===stop){
  fs.writeFileSync('ready','');
  for(let i=0;!fs.existsSync('release')&&i<1200;i++)
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!fs.existsSync('release'))throw Error('중단 시간 초과');
  log(['done',action]);
}
if(action==='close')fs.unlinkSync('owned');
if(stop==='fail-open'&&action==='open')throw Error('열기 실패');
if(stop==='double'&&action==='eval')throw Error('조회 실패');
if(stop==='double'&&action==='close')throw Error('종료 실패');
`;
}

async function verify(t,[file,...args],stop,signal){
  const dir=mkdtempSync(join(tmpdir(),'js-close-'));
  const path=name=>join(dir,name);
  const save=(name,data)=>writeFileSync(path(name),data,{mode:0o700,flag:'wx'});
  save('agent.cjs',recorder(stop));
  save('web.js','');
  save('index.html','');
  save('report.json',JSON.stringify({web:{sha256:createHash('sha256').digest('hex'),modules:['counter.jsx']}}));
  const script=fileURLToPath(new URL(file+'.mjs',import.meta.url));
  const child=spawn(process.execPath,[script,...args],{cwd:dir,
    env:{...process.env,TMPDIR:dir,AGENT_BROWSER_BIN:path('agent.cjs')},
    stdio:['ignore','ignore','pipe'],timeout:60000,killSignal:'SIGKILL'});
  let errors='',closed=false;
  child.stderr.setEncoding('utf8').on('data',s=>{errors+=s;});
  const result=once(child,'close').then(r=>{closed=true;return r;});
  t.after(async()=>{
    if(!closed){child.kill('SIGKILL');await result;}
    rmSync(dir,{recursive:true,force:true});
  });
  if(signal){
    const deadline=performance.now()+45000;
    while(!existsSync(path('ready'))&&!closed&&performance.now()<deadline)await wait(10);
    assert.ok(existsSync(path('ready')),errors);
    child.kill(signal);
    await wait(75);
    save('release','');
  }
  const [status,received]=await result;
  if(signal)assert.equal(received,signal,errors);
  else{
    assert.notEqual(status,0,errors);
    assert.equal(received,null,errors);
    if(stop==='double'){
      assert.match(errors,/조회 실패/);
      assert.match(errors,/종료 실패/);
    }else assert.match(errors,/열기 실패/);
  }
  assert.ok(existsSync(path('calls')),errors);
  const calls=readFileSync(path('calls'),'utf8').trim().split('\n').map(JSON.parse);
  const name=calls.find(row=>row[0]==='open')?.[1];
  const expected=[['list','other'],['open',name]];
  if(stop==='eval'||stop==='double')expected.push(['eval',name]);
  if(signal)expected.push(['done',stop]);
  expected.push(['close',name],['list','other']);
  assert.deepEqual(calls,expected);
  assert.match(name,/^[a-z0-9-]+-[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/);
  assert.equal(existsSync(path('owned')),false);
  assert.deepEqual(readdirSync(dir).filter(name=>name.startsWith('spinon-')),[]);
}

for(const entry of entries){
  test(entry[0]+' 열기 중 중단', t=>verify(t,entry,'open','SIGTERM'));
}
for(const [mode,signal] of [['eval','SIGINT'],['eval','SIGHUP'],['fail-open'],['double']]){
  test('원본 수집 '+(signal||mode), t=>verify(t,entries[0],mode,signal));
}
