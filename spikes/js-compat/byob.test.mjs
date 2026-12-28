import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const source=['headers','streams','byob','binary','multipart','fetch_objects'].map(name=>{
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  assert.ok(raw.startsWith('R"SPINONJS(') && raw.endsWith(')SPINONJS"'));
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}).join('\n');
// 테스트 프로세스의 브라우저 전역은 바꾸지 않는다.
const api=Function('globalThis',"'use strict';"+source+';return globalThis;')({crypto:globalThis.crypto});
const {Response,Blob,ReadableStream,ReadableStreamBYOBReader:Reader}=api;

test('기본 독자와 BYOB가 큰 본문에서 순서대로 바이트를 나눠 읽는다',async()=>{
  const pattern=Uint8Array.from({length:196623},(_,i)=>i%251);
  const body=new Response(pattern);
  const first=body.body.getReader();
  assert.deepEqual((await first.read()).value,pattern.slice(0,65536));
  first.releaseLock();
  const reader=new Reader(body.body);
  const view=new Uint8Array(65547).fill(99);
  const pending=reader.read(view.subarray(4,65543),{min:65539});
  assert.equal(view.byteLength,0);
  const {value,done}=await pending;
  assert.equal(done,false);
  assert.deepEqual(value,pattern.slice(65536,131075));
  assert.equal(new Uint8Array(value.buffer)[3],99);
  assert.equal(new Uint8Array(value.buffer)[65543],99);
  reader.releaseLock();
  const tail=[];
  for await (const chunk of body.body) tail.push(chunk);
  assert.deepEqual(Buffer.concat(tail),Buffer.from(pattern.slice(131075)));
  assert.equal(body.bodyUsed,true);
});

test('서로 다른 뷰와 동시 읽기가 본문 밖을 바꾸지 않고 마지막 조각을 끝으로 표시한다',async()=>{
  const reader=new Blob([new Uint8Array([1,2,3,4,5,6,7,8])]).stream().getReader({mode:'byob'});
  const [a,b,c]=await Promise.all([reader.read(new DataView(new ArrayBuffer(4),1,2)),
    reader.read(new Uint16Array(2)), reader.read(new Uint16Array(3),{min:2})]);
  assert.deepEqual([a.done,b.done,c.done],[false,false,true]);
  assert.equal(a.value.getUint16(0),258);
  assert.deepEqual([...new Uint8Array(b.value.buffer)],[3,4,5,6]);
  assert.deepEqual([...new Uint8Array(c.value.buffer)],[7,8,0,0,0,0]);
  assert.equal(c.value.length,1);
  await reader.closed;
  const end=await reader.read(new BigUint64Array(1));
  assert.equal(end.done,true);
  assert.equal(end.value.length,0);
});

test('실패한 입력은 잠금·소비를 변경하지 않고 재진입한 해제와 가짜 뷰를 거부한다',async()=>{
  const reply=new Response('abc');
  const reader=new Reader(reply.body);
  const view=new Uint8Array(4);
  await assert.rejects(reader.read(view,{min:5}),RangeError);
  await assert.rejects(reader.read(new Uint8Array(new SharedArrayBuffer(4))),TypeError);
  await assert.rejects(reader.read(new Uint8Array(new ArrayBuffer(4,{maxByteLength:8}))),TypeError);
  await assert.rejects(reader.read(new Proxy(view,{})),TypeError);
  assert.throws(()=>api.ReadableStreamDefaultReader.prototype.releaseLock.call(reader),TypeError);
  await assert.rejects(reader.read(view,{get min(){reader.releaseLock();return 1;}}),TypeError);
  assert.equal(view.byteLength,4);
  assert.equal(reply.bodyUsed,false);
  assert.equal(reply.body.locked,false);
  const next=new Reader(reply.body);
  Object.defineProperty(view,'constructor',{get(){throw Error('생성자 접근');}});
  Object.defineProperty(view,'byteOffset',{value:9999});
  const result=await next.read(view);
  assert.deepEqual([...result.value],[97,98,99]);
  assert.throws(()=>new Reader(new ReadableStream()),TypeError);
});

test('정렬 오류와 닫힘을 구분하고 취소 후 원본 Blob을 다시 읽는다',async()=>{
  const blob=new Blob(['abc']);
  const reader=new Reader(blob.stream());
  const first=await reader.read(new Uint16Array(2));
  assert.equal(first.value.length,1);
  const error=await reader.read(new Uint16Array(1)).catch(e=>e);
  assert.ok(error instanceof TypeError);
  await assert.rejects(reader.closed,e=>e===error);
  const alternate=new Reader(blob.stream());
  await alternate.cancel();
  const last=await alternate.read(new Uint8Array(1));
  assert.equal(last.done,true);
  assert.equal(last.value.length,0);
  assert.equal(await blob.text(),'abc');
});
