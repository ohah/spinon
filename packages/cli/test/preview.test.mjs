import assert from 'node:assert/strict';
import { once } from 'node:events';
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { decode, encode, hostRecord, openHost, profile } from '../src/preview-format.mjs';
import { download,endpoint,listen } from '../src/preview-app.mjs';
import { digest } from '../src/graph-files.mjs';

const target=profile('android');
const sample={code:'console.log("테스트")',shell:'<main>한글</main>'};
const route='/spinon/'+'a'.repeat(32);
const signal=new AbortController().signal;

test('대상·세대·내용이 맞는 개발 패킷만 읽는다',()=>{
  const {bytes,tag}=encode(target,3,sample);
  assert.deepEqual(decode(target,2,bytes,tag),{...sample,generation:3});
  const issue=encode(target,4,{issue:'BUILD'});
  assert.deepEqual(decode(target,3,issue.bytes,issue.tag),{generation:4,issue:'BUILD'});
  for (const field of Object.keys(target)) {
    assert.throws(()=>decode({...target,[field]:null},0,bytes,tag),{code:'STALE'});
  }
  for (const prior of [3,4]) assert.throws(()=>decode(target,prior,bytes,tag),{code:'STALE'});
  assert.throws(()=>decode(target,0,bytes,tag.slice(1)),{code:'STALE'});
  for (const change of [{generation:0},{generation:1.5},{issue:'BUILD'},{document:'abcd'},{extra:1}]) {
    const wrong=Buffer.from(JSON.stringify({...JSON.parse(bytes),...change}));
    assert.throws(()=>decode(target,0,wrong,digest(wrong)),{code:'STALE'});
  }
  for (const index of [0,6,10,-1]) {
    const record=JSON.parse(bytes);
    const doc=Buffer.from(record.document,'base64');
    doc[index<0?doc.length-1:index]=255;
    const bad=Buffer.from(JSON.stringify({...record,document:doc.toString('base64')}));
    assert.throws(()=>decode(target,0,bad,digest(bad)),{code:'STALE'});
  }
});

test('개발 앱의 같은 파일명이라도 교체하거나 링크로 바꾸면 설치하지 않는다',t=>{
  const directory=mkdtempSync(join(tmpdir(),'spinon-host-'));
  t.after(()=>rmSync(directory,{recursive:true,force:true}));
  const pkg={id:'dev.spinon.preview.p12345678abcdef09',app:'Spinon.app',dev:true};
  const record={...target,platform:'ios',architecture:'arm64'};
  const app=join(directory,pkg.app);
  mkdirSync(app);
  const script=join(app,'Spinon');
  writeFileSync(script,'123');
  writeFileSync(join(directory,'preview.json'),JSON.stringify(pkg));
  writeFileSync(join(directory,'host.json'),JSON.stringify(hostRecord(directory,record,pkg)));
  assert.deepEqual(openHost(directory,record),pkg);
  assert.throws(()=>openHost(directory,target),{code:'STALE'});
  writeFileSync(script,'321');
  assert.throws(()=>openHost(directory,record),{code:'STALE'});
  rmSync(script);
  symlinkSync('../preview.json',script);
  assert.throws(()=>openHost(directory,record),{code:'STALE'});
});

test('개발 URL은 로컬 주소·포트·경로·발급 토큰을 제한한다',()=>{
  const base='http://127.0.0.1:3000';
  assert.deepEqual(endpoint(base+route),{hostname:'127.0.0.1',port:3000,path:route});
  for (const url of ['https://127.0.0.1:3000','http://localhost:3000','http://0.0.0.0:3000',
    'http://127.1:3000','http://user@127.0.0.1:80','http://127.0.0.1:0','http://127.0.0.1:65536',base+'/..']) {
    assert.throws(()=>endpoint(url+route),{code:'USAGE'});
  }
  for (const suffix of ['?query','#part','/','a','\n']) assert.throws(()=>endpoint(base+route+suffix),{code:'USAGE'});
});

async function serve(t,server,path) {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  t.after(()=>{server.close();server.closeAllConnections();});
  return 'http://127.0.0.1:'+server.address().port+path;
}

test('임의 경로와 브라우저의 요청은 거부하고 동일 세대는 재전송하지 않는다',async t=>{
  let current=encode(target,1,sample);
  const {server,path}=listen(()=>current);
  const url=await serve(t,server,path);
  const address=endpoint(url);
  assert.equal((await fetch(url)).status,403);
  const headers={'x-spinon-preview':'1'};
  assert.equal((await fetch(url+'a',{headers})).status,403);
  assert.equal((await fetch(url,{headers:{...headers,origin:'null'}})).status,403);
  assert.equal((await fetch(url,{headers,method:'POST'})).status,403);
  const first=await download(address,target,null,signal);
  assert.equal(first.code,sample.code);
  assert.equal(await download(address,target,first,signal),null);
  current=encode(target,2,{issue:'BUILD'});
  assert.equal((await download(address,target,first,signal)).issue,'BUILD');
  current=encode(target,1,{issue:'PROJECT'});
  await assert.rejects(download(address,target,first,signal),{code:'STALE'});
});

test('다른 주소를 따라가지 않고 지나치게 긴 응답과 중단을 처리한다',async t=>{
  let tries=0;
  const server=createServer((req,res)=>{
    tries++;
    if (tries===1) return res.writeHead(302,{Location:'/elsewhere'}).end();
    if (tries===2) return res.writeHead(200,{'Content-Type':'application/octet-stream',
      'Content-Length':14000000,ETag:'"'+digest('')+'"'}).end();
    res.writeHead(200,{'Content-Type':'application/octet-stream','Content-Length':40,ETag:'"'+digest('')+'"'});
    res.write('short');
  });
  const address=endpoint(await serve(t,server,route));
  await assert.rejects(download(address,target,null,signal),{code:'STALE'});
  assert.equal(tries,1);
  await assert.rejects(download(address,target,null,signal),{code:'STALE'});
  const ctrl=new AbortController();
  const running=download(address,target,null,ctrl.signal);
  setTimeout(()=>ctrl.abort(),50);
  assert.equal(await running,null);
});
