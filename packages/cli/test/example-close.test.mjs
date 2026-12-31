// 명령 기록기로 네 진입점의 종료 순서를 확인한다. 브라우저와 앱 빌드는 별도로 실행한다.
import assert from 'node:assert/strict';
import {spawn,spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
import {once} from 'node:events';
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';

const projects=['check-counter','check-title','rotation/web','button-name/web'];
const files=["app.js","app.js.map","index.html"].map(name=>({name,bytes:0,
  sha256:"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}));
const fakeBuild=`
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
const out=process.argv[process.argv.indexOf('--out')+1];
mkdirSync(out);
const files=${JSON.stringify(files)};
for(const {name} of files)writeFileSync(join(out,name),'');
console.log(JSON.stringify({data:{files,bundler:'vite'}}));`;

function recorder(mode){
  return `#!${process.execPath}
const {appendFileSync,writeFileSync,existsSync,unlinkSync,readFileSync}=require('node:fs');
const args=process.argv.slice(2),[option,id,action]=args,mode=${JSON.stringify(mode)};
const log=value=>appendFileSync('actions',JSON.stringify(value)+'\\n');
log(args);
function hold(){
  writeFileSync('pending',action);
  for(let i=0;i<800&&!existsSync('release');i++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!existsSync('release'))process.exit(6);
}
if(option==='session'){
  const sessions=['default','spinon-record-other'];
  if(existsSync('owned'))sessions.push(readFileSync('owned','utf8'));
  console.log(JSON.stringify({success:true,data:{sessions}}));
}else if(option!=='--session')process.exit(7);
else if(action==='open'){
  if(mode==='opening')hold();
  writeFileSync('owned',id);
  log(['finished',action]);
}else if(action==='close'){
  if(!existsSync('owned')||readFileSync('owned','utf8')!==id)process.exit(8);
  unlinkSync('owned');
  if(mode==='close')process.exit(9);
}else if(action==='eval'&&args[3].includes('scale:devicePixelRatio,version:navigator.userAgent')){
  console.log('{}');
}else{
  if(mode==='action')hold();
  log(['finished',action]);
  process.exit(5);
}`;
}

async function exercise(t,script,mode){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-example-close-'));
  t.after(()=>rmSync(cwd,{recursive:true,force:true}));
  const put=(file,data)=>{
    const path=join(cwd,file);
    mkdirSync(dirname(path),{recursive:true});
    writeFileSync(path,data,{flag:'wx',mode:0o700});
  };
  const copy=file=>cpSync(new URL('../scripts/'+file,import.meta.url),join(cwd,'scripts',file));
  copy('record-host.mjs');
  copy(script+'.mjs');
  put('src/common.mjs','export const adb=null,devices=null,select=null,simctl=null;');
  put('src/native.mjs','export const preview=null;');
  put('src/main.mjs',fakeBuild);
  put('src/graph-files.mjs','export const digest=()=>'+JSON.stringify(files[0].sha256)+';');
  put('scripts/rotation/app/spinon.json','{}');
  put('agent-browser',recorder(mode));
  put('actions','');
  for(const {name} of files)put('web/'+name,'');
  put('web/report.json',JSON.stringify({files,platform:'web',bundler:'vite',mode:'production'}));
  const args=script==='check-counter'?['web']:script==='button-name/web'?['web','out']:['out','vite'];
  const child=spawn(process.execPath,['scripts/'+script+'.mjs',...args],{cwd,stdio:['ignore','ignore','pipe'],
    env:{...process.env,PATH:cwd+':'+process.env.PATH,AGENT_BROWSER_BIN:join(cwd,'agent-browser')}});
  let errors='';
  child.stderr.on('data',data=>{errors+=data;});
  const done=once(child,'close');
  const signal=mode==='opening'?'SIGTERM':mode==='action'?'SIGINT':null;
  const pending=()=>existsSync(join(cwd,'pending'));
  const timer=setTimeout(()=>child.kill('SIGKILL'),25000);
  try{
    if(signal){
      for(let i=0;i<600&&!pending()&&child.exitCode===null&&child.signalCode===null;i++)await sleep(20);
      assert.ok(pending(),errors);
      assert.ok(child.kill(signal));
      await sleep(100);
      put('release','');
    }
    const [code,reason]=await done;
    // 이전 수집기가 먼저 끝난 경우에도 늦게 반환한 열기 결과까지 관찰한다.
    const expected=signal?readFileSync(join(cwd,'pending'),'utf8'):null;
    const finished=()=>readFileSync(join(cwd,'actions'),'utf8').includes(JSON.stringify(['finished',expected]));
    if(signal)for(let i=0;i<200&&!finished();i++)await sleep(10);
    const actions=readFileSync(join(cwd,'actions'),'utf8').trim().split('\n').map(line=>JSON.parse(line));
    const opens=actions.filter(a=>a[2]==='open');
    const close=actions.findIndex(a=>a[2]==='close');
    t.diagnostic(JSON.stringify({script,mode,code,reason,close,remaining:existsSync(join(cwd,'owned'))}));
    assert.equal(reason,signal,errors);
    assert.equal(code,signal?null:1,errors);
    assert.equal(opens.length,1);
    const id=opens[0][1];
    assert.ok(close>=0,'종료 요청 누락');
    assert.ok(!existsSync(join(cwd,'owned')));
    assert.match(id,/^spinon-record-[a-f0-9-]{36}$/);
    assert.deepEqual(actions[0],['session','list','--json']);
    assert.deepEqual(actions[close],['--session',id,'close']);
    assert.deepEqual(actions.slice(close+1),[['session','list','--json']]);
    for(const a of actions.filter(a=>a[0]==='--session'))assert.equal(a[1],id);
    if(signal)assert.ok(actions.slice(0,close).some(a=>a[0]==='finished'&&a[1]===expected));
    if(mode==='close')assert.match(errors,/ close/);
    if(mode==='failure')assert.match(errors,/Command failed/);
  }finally{
    clearTimeout(timer);
    if(child.exitCode===null&&child.signalCode===null)child.kill('SIGKILL');
    await done;
  }
}

for(const script of projects){
  for(const mode of ['opening','action','failure','close']){
    test(script+' 브라우저 정리 '+mode,t=>exercise(t,script,mode));
  }
}

// 과거 입력의 예외는 두 수집일의 네 원본 메타데이터에만 적용한다.
test('버튼 이름의 이전 웹 수집기는 원본 메타데이터에서만 허용한다',t=>{
  const cwd=mkdtempSync(join(tmpdir(),'spinon-button-history-'));
  t.after(()=>rmSync(cwd,{recursive:true,force:true}));
  const script=fileURLToPath(new URL('../scripts/button-name/check.mjs',import.meta.url));
  for(const group of ['s08-button-name-2026-12-28','j12-activation-names-2026-12-29']){
    const directory=new URL('../../../spec/internal/evidence/'+group+'/',import.meta.url);
    for(const bundler of ['vite','rspack']){
      const folder=join(cwd,group,bundler);
      cpSync(new URL(bundler+'/',directory),folder,{recursive:true});
      const path=join(folder,'metadata.json');
      const original=readFileSync(path,'utf8');
      function check(ok){
        const result=spawnSync(process.execPath,[script,folder,'--verify'],{encoding:'utf8',timeout:15000});
        assert.ifError(result.error);
        assert.equal(result.status,ok?0:1,result.stderr);
        if(!ok)assert.match(result.stderr,/AssertionError/);
      }
      check(true);
      writeFileSync(path,original+' ');
      check(false);
      const data=JSON.parse(original);
      const current=name=>createHash('sha256').update(readFileSync(new URL('../scripts/'+name,import.meta.url))).digest('hex');
      data.source['../activation/check.mjs']=current('activation/check.mjs');
      writeFileSync(path,JSON.stringify(data)+' ');
      check(false);
      data.source['web.mjs']=current('button-name/web.mjs');
      writeFileSync(path,JSON.stringify(data));
      check(false);
      data.source['../record-host.mjs']=current('record-host.mjs');
      writeFileSync(path,JSON.stringify(data));
      check(true);
      data.source['../record-host.mjs']='0'.repeat(64);
      writeFileSync(path,JSON.stringify(data));
      check(false);
    }
  }
});
