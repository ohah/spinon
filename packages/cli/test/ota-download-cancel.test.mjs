// 서버나 검증기에 직접 신호를 보내지 않고 호출자가 중단한 CLI와 자식의 종료를 따로 확인한다.
import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const data={snapshotId:'새 묶음',wireBytes:1,fetchedObjects:0,reusedObjects:1,gzipObjects:0,fetchedBytes:0};
const verifier=`#!${process.execPath}
const fs=require('node:fs');
const {ROOT,STEP}=process.env;
const mark=key=>{
  const path=ROOT+'/'+key;
  fs.writeFileSync(path+'.new',String(process.pid));
  fs.renameSync(path+'.new',path);
};
if(process.argv[2]!=='unpack-stdin')process.exit(91);
process.on('SIGTERM',()=>mark('term'));
mark('started');
// 수정 전 CLI에서 고아가 된 프로세스도 다음 시험까지 계속 실행하지 않는다.
const guard=setInterval(()=>{
  if(!fs.existsSync(ROOT)||fs.existsSync(ROOT+'/stop'))process.exit(99);
},50);
const timeout=setTimeout(()=>process.exit(98),15000);
if(STEP==='starting')return;
const path=process.argv[6];
fs.mkdirSync(path);
fs.writeFileSync(path+'/result',STEP);
process.stdin.on('data',()=>mark('read'));
process.stdin.on('end',()=>{
  process.stdout.write('${JSON.stringify({ok:true,data})}',()=>mark('reported'));
  if(STEP!=='reported'){
    clearTimeout(timeout);
    clearInterval(guard);
  }
});
`;

// 이미 끝난 파일 작업의 반환만 보류한다. 명령의 신호 처리기와 실제 파일 연산을 유지한다.
const hold=`
const fs=require('node:fs');
const {ROOT,STEP}=process.env;
for(const name of ['mkdir','rename','rm']){
  const original=fs.promises[name];
  fs.promises[name]=async function(...args){
    const result=await original.apply(this,args);
    if((STEP==='reserve'&&name==='mkdir'&&args[0]===ROOT+'/out')||
       (STEP==='moved'&&name==='rename'&&args[1]===ROOT+'/out')||
       (STEP==='twice'&&name==='rm'&&args[0].includes('.spinon-download-'))){
      fs.writeFileSync(ROOT+'/paused','');
      for(let n=0;n<500&&!fs.existsSync(ROOT+'/release');n++)
        await new Promise(resolve=>setTimeout(resolve,10));
    }
    return result;
  };
}
require('node:module').syncBuiltinESMExports();
`;

function alive(pid){
  assert.ok(Number.isSafeInteger(pid)&&pid>0);
  try{process.kill(pid,0);return true;}
  catch(error){assert.equal(error.code,'ESRCH');return false;}
}

const cases=[
  ['headers','SIGINT'],['starting','SIGTERM'],['body','SIGHUP'],['reported','SIGINT'],
  ['reserve','SIGTERM'],['moved','SIGINT'],['twice','SIGTERM'],['other','SIGINT'],
];
for(const [step,signal] of cases){
  test('URL 수신 명령 취소와 종료 확인 · '+step,async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-cancel-'));
    const path=key=>join(root,key);
    const put=(key,value='')=>writeFileSync(path(key),value,{mode:0o700});
    const has=key=>existsSync(path(key));
    const bytes=key=>readFileSync(path(key),'utf8');
    const pid=()=>has('started')?Number(bytes('started')):null;
    const running=()=>pid()!==null&&alive(pid());
    const out=path('out'),temp=path('tmp');
    const artifact={reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},
      executable:path('spinon-publish')};
    let calls=0,closed=0,child;
    const server=createServer((req,res)=>{
      calls++;
      res.on('close',()=>closed++);
      if(calls===1&&step==='headers')return;
      if(calls===1&&['starting','body','twice','other'].includes(step))res.write('a');
      else res.end('a');
    });
    t.after(async()=>{
      if(child?.exitCode===null&&child.signalCode===null)child.kill('SIGKILL');
      server.closeAllConnections();
      server.close();
      put('stop');
      for(let i=0;i<100&&running();i++)await sleep(20);
      rmSync(root,{recursive:true,force:true});
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    mkdirSync(temp);
    put('cargo','#!/bin/sh\nprintf %s "$ARTIFACT"\n');
    put('spinon-publish',verifier);
    put('hold.cjs',hold);
    function launch(mode){
      const args=[cli,'pull-url','--base','base','--config','config','--out',out,
        '--url','http://127.0.0.1:'+server.address().port+'/?private=never','--json',
        '--timeout-ms','12000','--max-wire-bytes','1'];
      if(['reserve','moved','twice'].includes(mode))args.unshift('--require',path('hold.cjs'));
      const env={...process.env,ROOT:root,STEP:mode,PATH:root,TMPDIR:temp,TEMP:temp,TMP:temp,
        ARTIFACT:JSON.stringify(artifact)};
      return new Promise(resolve=>{
        child=execFile(process.execPath,args,{env,timeout:19000,killSignal:'SIGKILL'},
          (error,stdout,stderr)=>resolve({code:error?error.code:0,signal:error?.signal,stdout,stderr}));
      });
    }
    const done=launch(step);
    async function waitFor(check){
      for(let i=0;i<1000&&!check()&&child.exitCode===null&&child.signalCode===null;i++)await sleep(10);
      assert.ok(check(),step+' 단계에 도달하지 못했습니다');
    }
    const paused=['reserve','moved'].includes(step);
    const marker={starting:'started',reported:'reported'}[step]??(paused?'paused':'read');
    await waitFor(()=>step==='headers'?calls===1:has(marker));
    assert.equal(calls,1);
    if(!paused&&step!=='headers')assert.ok(running());
    assert.equal(has('out'),paused);
    if(step==='other')put('out','기존 파일');
    assert.ok(child.kill(signal));
    if(step==='twice'){
      await waitFor(()=>has('paused'));
      assert.ok(child.kill('SIGINT'));
    }
    if(paused||step==='twice'){
      await sleep(100);
      put('release');
    }
    const result=await done;
    for(let i=0;i<100&&!closed;i++)await sleep(10);
    const leftovers=()=>readdirSync(temp).length+readdirSync(root).filter(n=>n.startsWith('.spinon-download-')).length;
    t.diagnostic(JSON.stringify({step,signal:result.signal,calls,closed,started:has('started'),alive:running(),
      leftovers:leftovers(),out:has('out'),published:has('out/result')}));
    assert.deepEqual(result,{code:null,signal,stdout:'',stderr:''});
    assert.equal(has('started'),step!=='headers');
    assert.equal(running(),false);
    assert.equal(has('term'),false);
    assert.equal(leftovers(),0);
    assert.deepEqual([calls,closed],[1,1]);
    if(step==='moved'){
      assert.equal(bytes('out/result'),'moved');
      return;
    }
    if(step==='other'){
      assert.equal(bytes('out'),'기존 파일');
      rmSync(out);
    }
    assert.equal(has('out'),false);
    const retry=await launch('retry');
    assert.equal(retry.code,0,retry.stderr);
    assert.deepEqual(JSON.parse(retry.stdout).data,data);
    assert.equal(bytes('out/result'),'retry');
    assert.deepEqual([calls,closed,leftovers(),running()],[2,2,0,false]);
  });
}
