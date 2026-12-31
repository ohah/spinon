// CLI를 자식 프로세스로 실행하고 Cargo와 발행기의 응답만 바이트 단위로 바꾼다.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const data={snapshotId:'저장�\u{1f4c4}',wireBytes:1,fetchedObjects:1,reusedObjects:0,gzipObjects:0,fetchedBytes:1};
const json=Buffer.from(JSON.stringify({ok:true,data}));

function replace(bytes,invalid) {
  const i=bytes.indexOf('�');
  assert.ok(i>=0);
  return Buffer.concat([bytes.subarray(0,i),Buffer.from(invalid),bytes.subarray(i+3)]);
}

const cases=[
  ['ff',replace(json,[0xff]),'InvalidJson'],
  ['incomplete',replace(json,[0xe2,0x82]),'InvalidJson'],
  ['surrogate',replace(json,[0xed,0xa0,0x80]),'InvalidJson'],
  ['bom',Buffer.concat([Buffer.from([0xef,0xbb,0xbf]),json]),'InvalidJson'],
  ['nbsp',Buffer.concat([json,Buffer.from('\u00a0')]),'InvalidJson'],
  ['blank',Buffer.from(' \n\r\t'),'EmptyReport'],
  ['valid',Buffer.concat([Buffer.from('\n\t'),json,Buffer.from(' \r\n')]),null],
];

async function setup(t,command) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-report-bytes-'));
  const file=name=>join(dir,name);
  const temp=mkdtempSync(file('tools-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const out=file('received');
  const remote=command==='pull-url';
  const args=[cli,command,'--base','base','--config','config','--out',out,'--max-wire-bytes','1','--json'];
  let requests=0,calls=0,builds=0;
  if(remote){
    const server=createServer((_req,res)=>{requests++;res.end('a');});
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    t.after(()=>{server.closeAllConnections();server.close();});
    args.push('--url','http://127.0.0.1:'+server.address().port+'/fixture');
  }else args.push('--graph','candidate');
  const tool=file('발행기�');
  const build=Buffer.from(JSON.stringify({
    reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:tool,
  })+'\n');
  writeFileSync(file('cargo'),'#!/bin/sh\nprintf b >> "$PATH/builds"\n/bin/cat "$PATH/build"\n',{mode:0o700});
  writeFileSync(tool,[
    '#!'+process.execPath,
    "const fs=require('node:fs');",
    "fs.appendFileSync(process.env.PATH+'/calls','x');",
    "const raw=fs.readFileSync(process.env.PATH+'/body');",
    "function reply(){",
    "  process.stderr.write('비공개 원문');",
    "  const cut=raw.indexOf('�')+1;",
    "  process.stdout.write(raw.subarray(0,cut));",
    "  setTimeout(()=>process.stdout.write(raw.subarray(cut)),10);",
    "}",
    "if(process.argv[2]==='unpack-stdin'){",
    "  fs.mkdirSync(process.argv[6]);",
    "  process.stdin.resume();process.stdin.on('end',reply);",
    "}else if(process.argv[2]==='pack-local')reply();",
    "else process.exit(90);",
  ].join('\n')+'\n',{mode:0o700});
  return async function invoke(label,raw,reason){
    const badBuild=reason==='BuildReport';
    writeFileSync(file('build'),badBuild?replace(build,[0xff]):build);
    writeFileSync(file('body'),raw);
    const env={...process.env,PATH:dir,TMPDIR:temp,TMP:temp,TEMP:temp};
    const result=await new Promise(resolve=>execFile(process.execPath,args,{env,timeout:15000},
      (error,stdout,stderr)=>resolve({code:error?.code??0,stdout,stderr})));
    builds++;
    if(!badBuild)calls++;
    assert.equal(result.stderr,'');
    assert.ok(!result.stdout.includes(dir)&&!result.stdout.includes('비공개'));
    const packet=JSON.parse(result.stdout);
    console.log(command,label,result.code,packet.error?.details?.reason??'정상',existsSync(out));
    assert.equal(result.code,reason?4:0,label);
    if(reason){
      assert.equal(packet.error.code,'TOOLCHAIN');
      assert.deepEqual(packet.error.details,{reason,exitCode:0});
      assert.ok(!result.stdout.includes('저장'));
    }else assert.deepEqual(packet.data,data);
    assert.equal(readFileSync(file('builds'),'utf8'),'b'.repeat(builds));
    assert.equal(existsSync(file('calls'))?readFileSync(file('calls'),'utf8'):'','x'.repeat(calls));
    assert.equal(requests,remote?calls:0);
    assert.equal(existsSync(out),remote&&!reason);
    assert.deepEqual(readdirSync(temp),[]);
    assert.ok(!readdirSync(dir).some(name=>name.startsWith('.spinon-download-')));
  };
}

for(const command of ['pack-local','pull-url']){
  test(command+' · 깨진 UTF-8과 정상 대체 문자를 구분하고 다시 실행한다',async t=>{
    const invoke=await setup(t,command);
    for(const row of cases)await invoke(...row);
  });
  test(command+' · 깨진 빌드 경로를 다른 도구 이름으로 바꾸지 않는다',async t=>{
    const invoke=await setup(t,command);
    await invoke('cargo',json,'BuildReport');
    await invoke('retry',json,null);
  });
}
