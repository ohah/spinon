import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {once} from 'node:events';
import {chmodSync,existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const data={snapshotId:'재시도',wireBytes:1,fetchedObjects:0,reusedObjects:1,gzipObjects:0,fetchedBytes:0};

// 신호를 무시하는 검증기라도 이 시험 자체는 유한 시간 안에 끝난다.
const script=`#!${process.execPath}
const fs=require('node:fs');
const {TRACK,MODE}=process.env;
const mark=s=>fs.appendFileSync(TRACK,s+' ');
if(process.argv[2]!=='unpack-stdin')process.exit(90);
fs.writeFileSync(TRACK+'.pid',String(process.pid));
process.on('SIGTERM',()=>mark('term'));
process.stderr.write('비공개 검증기');
const dir=process.argv[6];
fs.mkdirSync(dir);
fs.writeFileSync(dir+'/result',MODE);
mark('started');
const timer=setTimeout(()=>{mark('fallback');process.exit(99);},4000);
// 호출자가 본문을 보낸 상태와 검증기가 첫 바이트를 읽은 상태를 구별한다.
if(MODE==='starting')return;
process.stdin.on('data',bytes=>{
  mark('read'+bytes.length);
  if(MODE==='reject'||MODE==='early'){
    process.exitCode=MODE==='reject'?1:0;
    process.stdout.write(MODE==='reject'?'{"ok":false,"error":"Signature"}':'${JSON.stringify({ok:true,data})}');
    clearTimeout(timer);
    process.stdin.destroy();
  }
});
process.stdin.on('end',()=>{
  mark('eof');
  if(MODE==='success'||MODE==='after'||MODE==='parse'){
    process.stdout.write('${JSON.stringify({ok:true,data})}');
    if(MODE!=='after')clearTimeout(timer);
  }
});
`;

// 성공 응답을 읽는 동기 구간에서만 지연한다. Cargo 출력과 다른 JSON은 그대로 처리한다.
const delay=`
const parse=JSON.parse;
JSON.parse=function(...args){
  const report=parse.apply(this,args);
  if(report?.ok && report?.data?.snapshotId==='재시도'){
    require('node:fs').appendFileSync(process.env.TRACK,'parse ');
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,2100);
  }
  return report;
};
`;

const cases=[
  ['headers',3,{reason:'Timeout'}],
  ['starting',3,{reason:'Timeout'}],
  ['during',3,{reason:'Timeout'}],
  ['after',3,{reason:'Timeout'}],
  ['size',3,{reason:'Size',source:'body',maxWireBytes:1,observedBytes:2}],
  ['disconnect',3,{reason:'Interrupted'}],
  ['reject',3,{reason:'Signature'}],
  ['early',3,{reason:'Interrupted'}],
  ['parse',3,{reason:'Timeout'}],
  ['unavailable',4,{reason:'Unavailable'}],
];
for(const [mode,status,details] of cases){
  test('OTA 수신 중단과 같은 경로의 명시적 재시도 · '+mode,async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-stop-'));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    const temp=mkdtempSync(join(root,'temporary-'));
    const out=join(root,'result'),tool=join(root,'spinon-publish');
    const artifact={reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:tool};
    writeFileSync(join(root,'cargo'),'#!/bin/sh\nprintf %s "$ARTIFACT"\n',{mode:0o700});
    writeFileSync(tool,script,{mode:0o700});
    const hook=join(root,'delay.cjs');
    writeFileSync(hook,delay);
    let calls=0,closed=0;
    const server=createServer((req,res)=>{
      const action=calls++===0?mode:'success';
      const track=join(root,action);
      let poll;
      res.on('close',()=>{closed++;clearInterval(poll);});
      if(action==='headers')return;
      if(action==='success'||action==='after'||action==='parse')return res.end('a');
      res.write('a');
      if(action!=='size'&&action!=='disconnect')return;
      // 첫 조각이 검증기에 도착한 뒤 두 번째 조각이나 연결 중단을 전달한다.
      poll=setInterval(()=>{
        if(!existsSync(track)||!readFileSync(track,'utf8').includes('read1'))return;
        clearInterval(poll);
        if(action==='size')res.write('b');
        else res.destroy();
      },10);
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    t.after(()=>{server.closeAllConnections();server.close();});

    async function invoke(action,n){
      const track=join(root,action);
      chmodSync(tool,action==='unavailable'?0o600:0o700);
      const env={...process.env,PATH:root,TMPDIR:temp,TMP:temp,TEMP:temp,
        ARTIFACT:JSON.stringify(artifact),TRACK:track,MODE:action};
      const args=[cli,'pull-url','--base','base','--config','config','--out',out,
        '--url','http://127.0.0.1:'+server.address().port+'/?private=never',
        '--timeout-ms','1800','--max-wire-bytes','1','--json'];
      if(action==='parse')args.unshift('--require',hook);
      const result=await new Promise(resolve=>execFile(process.execPath,args,{env,timeout:12000},
        (error,stdout,stderr)=>resolve({code:error?.code??0,stdout,stderr})));
      assert.equal(result.stderr,'');
      assert.ok(!result.stdout.includes(root));
      assert.doesNotMatch(result.stdout,/private=|비공개|127\.0\.0\.1/);
      const packet=JSON.parse(result.stdout);
      const marks=existsSync(track)?readFileSync(track,'utf8').trim().split(' '):[];
      const leftovers=readdirSync(temp).length+readdirSync(root).filter(x=>x.startsWith('.spinon-download-')).length;
      const published=existsSync(out);
      t.diagnostic(JSON.stringify({mode,action,code:result.code,details:packet.error?.details,marks,
        calls,closed,leftovers,published}));
      assert.equal(leftovers,0);
      assert.equal(published,action==='success');
      assert.deepEqual([calls,closed],[n,n]);
      if(action==='unavailable'||action==='headers'){
        assert.deepEqual(marks,[]);
        assert.equal(existsSync(track+'.pid'),false);
      }else{
        assert.ok(existsSync(track+'.pid'),action+' 검증기 시작 기록이 없습니다');
        const pid=Number(readFileSync(track+'.pid','utf8'));
        assert.ok(Number.isSafeInteger(pid)&&pid>0);
        assert.throws(()=>process.kill(pid,0),{code:'ESRCH'});
        assert.equal(marks.filter(s=>s==='started').length,1);
        if(action==='starting')assert.deepEqual(marks,['started']);
        else assert.ok(marks.includes('read1'));
        if(['after','success','parse'].includes(action))assert.ok(marks.includes('eof'));
        if(action==='parse')assert.ok(marks.includes('parse'));
      }
      return {packet,code:result.code,marks};
    }
    const first=await invoke(mode,1);
    assert.deepEqual(first.packet.error?.details,details);
    assert.equal(first.packet.error.code,status===4?'TOOLCHAIN':'PROJECT');
    assert.equal(first.code,status);
    assert.ok(!first.marks.includes('fallback'));
    assert.ok(!first.marks.includes('read2'));
    assert.equal(first.marks.filter(s=>s==='read1').length,['unavailable','headers','starting'].includes(mode)?0:1);
    const second=await invoke('success',2);
    assert.equal(second.code,0);
    assert.deepEqual(second.packet.data,data);
    assert.equal(readFileSync(join(out,'result'),'utf8'),'success');
  });
}
