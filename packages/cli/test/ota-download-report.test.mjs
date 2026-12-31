import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {run} from '../src/common.mjs';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const cap=8*1024*1024;

// CLI가 이미 동기 명령에 적용하는 바이트 수와 결과를 독립적으로 확인한다.
test('동기 도구의 표준 출력은 8 MiB까지만 허용한다',()=>{
  const emit=(n,options)=>run(process.execPath,['-e','process.stdout.write(Buffer.alloc('+n+',32))'],options);
  assert.equal(emit(cap).ok,true);
  assert.equal(emit(cap+1).error,'ENOBUFS');
  const raw=emit(cap,{encoding:'buffer'});
  assert.equal(raw.ok,true);
  assert.ok(Buffer.isBuffer(raw.out));
  assert.equal(raw.out.length,cap);
  assert.equal(emit(cap+1,{encoding:'buffer'}).error,'ENOBUFS');
});

for(const kind of ['exact','excess','stream']){
  test('수신 검증기의 응답 크기와 HTTP 전송량 구별 · '+kind,async t=>{
    const dir=mkdtempSync(join(tmpdir(),'spinon-unpack-'));
    const temp=mkdtempSync(join(dir,'실행-'));
    t.after(()=>rmSync(dir,{force:true,recursive:true}));
    let calls=0,closed=0;
    const server=createServer((request,res)=>{
      calls++;
      res.on('close',()=>closed++);
      if(request.url==='/stream')res.write('a');
      else res.end('a');
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    t.after(()=>{server.closeAllConnections();server.close();});
    const tool=join(dir,'spinon-publish');
    const build={reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:tool};
    writeFileSync(join(dir,'cargo'),'#!/bin/sh\nprintf %s "$TEST_BUILD"\n',{mode:0o700});
    const data={snapshotId:'한',wireBytes:1,fetchedObjects:0,reusedObjects:1,gzipObjects:0,fetchedBytes:0};
    const body=JSON.stringify({ok:true,data});
    assert.equal(Buffer.byteLength(body),body.length+2);
    const toolScript=[
      '#!'+process.execPath,
      "const fs=require('node:fs');",
      "if(process.argv[2]!=='unpack-stdin')process.exit(90);",
      "fs.appendFileSync(process.env.TEST_CALLS,'x');",
      "const mode=process.env.TEST_MODE;",
      "fs.mkdirSync(process.argv[6]);",
      "process.stderr.write('비공개 원문');",
      'const report='+JSON.stringify(body)+';',
      "function output(){",
      "  const extra=mode==='ordinary'?0:"+cap+"-Buffer.byteLength(report)+Number(mode!=='exact');",
      "  process.stdout.write(report+' '.repeat(extra));",
      "}",
      "if(mode==='stream'){output();setInterval(()=>{},1000);}",
      "else {process.stdin.resume();process.stdin.on('end',output);}",
    ].join('\n');
    writeFileSync(tool,toolScript+'\n',{mode:0o700});
    const counter=join(dir,'calls'),out=join(dir,'received');
    async function invoke(mode,n){
      const args=[cli,'pull-url','--base','base','--config','대상','--out',out,'--max-wire-bytes','1',
        '--timeout-ms','5000','--url','http://127.0.0.1:'+server.address().port+'/'+mode,'--json'];
      const env={...process.env,PATH:dir,TMPDIR:temp,TEMP:temp,TMP:temp,
        TEST_BUILD:JSON.stringify(build),TEST_CALLS:counter,TEST_MODE:mode};
      const result=await new Promise(resolve=>execFile(process.execPath,args,{env,timeout:15000},
        (error,stdout,stderr)=>resolve({code:error?.code??0,stdout,stderr})));
      assert.equal(result.stderr,'');
      assert.ok(!result.stdout.includes(dir)&&!result.stdout.includes('비공개'));
      const packet=JSON.parse(result.stdout);
      const success=mode==='exact'||mode==='ordinary';
      console.log(mode,'본문 1바이트, 결과',result.code,packet.error?.details?.reason??'정상');
      assert.equal(result.code,success?0:4);
      if(success)assert.deepEqual(packet.data,data);
      else{
        assert.equal(packet.error.code,'TOOLCHAIN');
        assert.deepEqual(packet.error.details,{reason:'OutputLimit'});
      }
      assert.equal(existsSync(out),success);
      assert.deepEqual(readdirSync(temp),[]);
      assert.ok(!readdirSync(dir).some(name=>name.startsWith('.spinon-download-')));
      assert.equal(readFileSync(counter,'utf8'),'x'.repeat(n));
      assert.deepEqual([calls,closed],[n,n]);
    }
    await invoke(kind,1);
    if(kind!=='exact')await invoke('ordinary',2);
  });
}
