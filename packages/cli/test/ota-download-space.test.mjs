import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const data={snapshotId:'B',wireBytes:1,fetchedObjects:1,reusedObjects:0,gzipObjects:0,fetchedBytes:1};

// 파일 시스템을 채우지 않고 수신 명령의 해당 쓰기 한 번만 실패시킨다.
const hook=`
const fs=require('node:fs');
const {STEP,FAILURE,OUT,TRACK}=process.env;
const original=fs.promises[STEP];
fs.promises[STEP]=async function(...args){
  if(STEP==='mkdtemp'?args[0].endsWith('.spinon-download-'):args[STEP==='rename'?1:0]===OUT){
    fs.appendFileSync(TRACK,'fail ');
    throw Object.assign(new Error(OUT),{code:FAILURE});
  }
  return original(...args);
};
require('node:module').syncBuiltinESMExports();
`;

// 임시 경로 안에서만 자료를 쓰고 본문 종료를 확인하는 시험 검증기다.
const program=`#!${process.execPath}
const fs=require('node:fs');
const {STEP,TRACK}=process.env;
const out=process.argv[6];
const bytes=fs.readFileSync(0);
if(bytes.toString()!=='b')process.exit(90);
fs.appendFileSync(TRACK,'done ');
fs.mkdirSync(out);
fs.writeFileSync(out+'/data',bytes);
if(STEP==='validator'){
  process.exitCode=1;
  console.log(JSON.stringify({ok:false,error:'InsufficientSpace'}));
}else console.log('${JSON.stringify({ok:true,data})}');
`;

for(const [step,code] of [
  ['mkdtemp','ENOSPC'],['mkdir','EDQUOT'],['rename','ENOSPC'],['rename','EACCES'],['validator','InsufficientSpace'],
]){
  test('수신 저장 오류와 같은 경로 재시도 · '+step+' '+code,async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-space-'));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    const temp=mkdtempSync(join(root,'tool-'));
    const tool=join(root,'spinon-publish'),track=join(root,'track'),out=join(root,'비공개');
    const preload=join(root,'hook.cjs');
    writeFileSync(preload,hook);
    writeFileSync(tool,program,{mode:0o700});
    writeFileSync(join(root,'cargo'),'#!/bin/sh\nprintf %s "$ARTIFACT"\n',{mode:0o700});
    const artifact={reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:tool};
    let calls=0;
    const server=createServer((_req,res)=>{calls++;res.end('b');});
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    t.after(()=>{server.closeAllConnections();server.close();});
    async function run(action){
      const env={...process.env,PATH:root,TMPDIR:temp,TEMP:temp,TMP:temp,OUT:out,TRACK:track,
        STEP:action,FAILURE:code,ARTIFACT:JSON.stringify(artifact)};
      const args=[cli,'pull-url','--config','target','--base','base','--out',out,
        '--url','http://127.0.0.1:'+server.address().port+'/?private=1','--json'];
      if(['mkdir','mkdtemp','rename'].includes(action))args.unshift('--require',preload);
      const result=await new Promise(resolve=>execFile(process.execPath,args,{env,timeout:10000},
        (error,stdout,stderr)=>resolve({status:error?.code??0,stdout,stderr})));
      assert.equal(result.stderr,'');
      assert.equal(result.status,action==='retry'?0:3);
      assert.ok(!result.stdout.includes(root));
      assert.doesNotMatch(result.stdout,/private=|비공개|127\.0\.0\.1/);
      assert.deepEqual(readdirSync(temp),[]);
      assert.ok(!readdirSync(root).some(name=>name.startsWith('.spinon-download-')));
      return JSON.parse(result.stdout);
    }
    const {error}=await run(step);
    const steps=readFileSync(track,'utf8').trim();
    t.diagnostic(JSON.stringify({step,code,steps,calls,reason:error.details.reason,visible:existsSync(out)}));
    assert.equal(steps,step==='mkdtemp'?'fail':step==='validator'?'done':'done fail');
    assert.equal(calls,step==='mkdtemp'?0:1);
    assert.equal(existsSync(out),false);
    assert.equal(error.code,'PROJECT');
    assert.deepEqual(error.details,{reason:code==='EACCES'?'TransportOrStorage':'InsufficientSpace'});
    if(code!=='EACCES')assert.match(error.message,/저장 공간/);
    const before=calls;
    assert.deepEqual((await run('retry')).data,data);
    assert.equal(calls,before+1);
    assert.equal(readFileSync(join(out,'data'),'utf8'),'b');
  });
}
