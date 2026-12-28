import test from 'node:test';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createServer } from 'node:net';
import { dirname } from 'node:path';
import { existsSync, statSync } from 'node:fs';
import { WebSocket } from 'ws';
import { debugScript, inspectorServer } from '../src/inspector.mjs';
import { nativeBuild } from '../src/native.mjs';

const id = 'dev.spinon.preview.p1234567890abcdef';
const device = {platform:'ios'};
const url = server=>'ws://'+server.ready().url.split('?ws=')[1];

async function refused(address,options) {
  const ws = new WebSocket(address,{handshakeTimeout:1000,...options});
  ws.on('error',()=>{});
  return new Promise((resolve,reject)=>{
    ws.on('open',()=>{ws.terminate(); reject(Error('허용되지 않은 연결'));});
    ws.on('close',resolve);
  });
}

test('단일 모바일 개발 번들 외에는 Inspector를 받을 수 없다',async()=>{
  const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
  const project = fileURLToPath(new URL('../scripts/inspector',import.meta.url));
  for(const args of [['build'],['dev','--platform','web'],['dev','--platform','ios','--chunks'],['graph'],['preview'],['dev','--inspector']]) {
    const res = spawnSync(process.execPath,[cli,...args,'--project',project,'--inspector','--json'],{encoding:'utf8'});
    assert.equal(res.status,2);
    assert.equal(JSON.parse(res.stdout).error.code,'USAGE');
  }
  for(const [dev,shell,target] of [[false,'doc'],[true,undefined],[true,'doc','graph']]) {
    assert.throws(()=>nativeBuild('ios','x','',dev,shell,false,undefined,target,
      undefined,undefined,undefined,undefined,false,undefined,undefined,true),{code:'USAGE'});
  }
  await assert.rejects(inspectorServer({platform:'android',id:'phone'},id),{code:'DEVICE'});
  await assert.rejects(inspectorServer(device,id+';'),{code:'DEVICE'});
});

test('첫 행을 보정한 인라인 원본과 8 MiB 한도를 적용한다',()=>{
  const map = JSON.stringify({mappings:'AAAA',sourcesContent:['가']});
  const report = {files:[{name:'app.js'}]};
  const code = debugScript({code:'가',map,report});
  assert.equal(report.files[0].bytes,Buffer.byteLength(code));
  assert.equal(report.files[0].sha256,createHash('sha256').update(code).digest('hex'));
  assert.ok(code.startsWith('가\n//# sourceURL=spinon:///app.js\n'));
  const content = JSON.parse(Buffer.from(code.split('base64,')[1],'base64'));
  assert.deepEqual(content,{mappings:';AAAA',sourcesContent:['가']});
  assert.throws(()=>debugScript({code:'가'.repeat(2796202),map}),{code:'BUILD'});
});

test('로컬 연결의 경로·출처·단독 소유와 재시작 경계를 지킨다',{timeout:10000},async t=>{
  const server = await inspectorServer(device,id);
  t.after(()=>server.close());
  assert.equal(statSync(dirname(server.path)).mode & 0o777,0o700);
  const address = url(server);
  assert.match(address,/^ws:\/\/127\.0\.0\.1:\d+\/[a-f0-9]{48}$/);
  const target = createServer();
  target.listen(server.path);
  await once(target,'listening');
  t.after(()=>target.close());
  await refused(new URL('/',address));
  await refused(address+'x');
  await refused(address,{origin:'https://example.invalid'});
  await refused(address,{origin:'null'});
  await refused(address,{headers:{host:'localhost'}});
  const connected = once(target,'connection');
  const ws = new WebSocket(address,{origin:'devtools://devtools'});
  await once(ws,'open');
  const [app] = await connected;
  await refused(address);
  const read = once(app,'data');
  ws.send('{\n"id":1,\n"method":"Runtime.enable"}');
  assert.equal(String((await read)[0]),'{"id":1,"method":"Runtime.enable"}\n');
  const received = [];
  ws.on('message',bytes=>received.push(JSON.parse(bytes)));
  const second = new Promise(resolve=>ws.on('message',()=>{if(received.length===2)resolve();}));
  const bytes=Buffer.from('{"value":"가🚀"}\n{"id":1}\n');
  app.write(bytes.subarray(0,11));
  app.write(bytes.subarray(11));
  await second;
  assert.deepEqual(received,[{value:'가🚀'},{id:1}]);
  const closed=once(ws,'close');
  server.reset();
  await closed;
  assert.equal(existsSync(server.path),false);
  assert.notEqual(url(server),address);
  await refused(address);
  server.close();
  assert.equal(existsSync(dirname(server.path)),false);
});

test('이진·잘못된 JSON·과대 프레임을 앱 명령으로 넘기지 않는다',{timeout:10000},async t=>{
  const server = await inspectorServer(device,id);
  t.after(()=>server.close());
  let bytes=0;
  const target = createServer(sock=>sock.on('data',part=>{bytes+=part.length;}));
  target.listen(server.path);
  await once(target,'listening');
  t.after(()=>target.close());
  for(const input of [Buffer.from('{}'),'broken','{"id":1}',' '.repeat(1048577)]) {
    const ws=new WebSocket(url(server));
    await once(ws,'open');
    const closed=once(ws,'close');
    ws.send(input);
    await closed;
  }
  assert.equal(bytes,0);
});
