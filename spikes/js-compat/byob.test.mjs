import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import {ledger} from './body-ledger.mjs';

const source=['headers','streams','byob','live_bytes','binary','multipart','response_stream','fetch_objects'].map(name=>{
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  assert.ok(raw.startsWith('R"SPINONJS(') && raw.endsWith(')SPINONJS"'));
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}).join('\n');
// 테스트 프로세스의 브라우저 전역은 바꾸지 않는다.
const session=pool=>Function('globalThis','resizeBody',"'use strict';"+source+';return globalThis;')(
  {crypto:globalThis.crypto},pool.resize);
const api=session(ledger());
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

test('문서 앱의 응답 스트림 입력에서 원본과 복제의 잠금과 오류를 구분한다',async()=>{
  const input=readFileSync(new URL('../../packages/cli/scripts/response-input.js',import.meta.url),'utf8');
  const checks=Function('Response','ReadableStream',input+';return responseChecks;')(Response,ReadableStream);
  let n=0;
  await checks(value=>{assert.ok(value,'비교 '+n);n++;},true);
  assert.equal(n,28);
});

test('0바이트 조각이 계속 와도 개수 상한에서 읽기를 중단한다',async()=>{
  let calls=0, cancelled;
  const response=new Response(new ReadableStream({
    pull(c){c.enqueue(new Uint8Array());calls++;},
    cancel(reason){cancelled=reason;return new Promise(()=>{});},
  },{highWaterMark:0}));
  await assert.rejects(response.bytes(),e=>e===cancelled && e instanceof RangeError);
  assert.equal(calls,4097);
  assert.equal(response.bodyUsed,true);
  await assert.rejects(response.text(),TypeError);
  const exactly=new Response(new ReadableStream({
    start(c){for(let i=0;i<4096;i++) c.enqueue(new Uint8Array());c.close();},
  }));
  assert.equal(await exactly.text(),'');
});

test('느린 복제가 대기 한도에 닿으면 양쪽과 생산자에게 같은 오류를 보낸다',async()=>{
  for (const size of [0,65536]) {
    let cancelled;
    const response=new Response(new ReadableStream({
      pull(c){c.enqueue(new Uint8Array(size));},
      cancel(reason){cancelled=reason;throw Error('별도 취소 오류');},
    }));
    const branch=response.clone();
    const reader=response.body.getReader();
    const closed=reader.closed.catch(error=>error);
    let count=0;
    await assert.rejects(async()=>{
      while(!(await reader.read()).done) count++;
    }, e=>e===cancelled && e instanceof RangeError);
    assert.equal(await closed,cancelled);
    assert.ok(count<=(size?17:4097));
    await assert.rejects(branch.text(),e=>e===cancelled);
  }
});

test('복제 후 생산자 오류와 취소 실패를 대기 중인 두 갈래 모두에 전달한다',async()=>{
  const fault={kind:'실패'};
  let control;
  const r=new Response(new ReadableStream({start(c){control=c;}}));
  const other=r.clone();
  const left=r.text(), right=other.text();
  control.error(fault);
  await Promise.all([left,right].map(p=>assert.rejects(p,e=>e===fault)));
  const source=new Response(new ReadableStream({cancel(){throw fault;}}));
  const clone=source.clone();
  await Promise.all([source,clone].map(v=>assert.rejects(v.body.cancel(),e=>e===fault)));
});

test('버퍼 속성의 재정의로 한도를 우회하지 않고 잘못된 보기를 거절한다',async()=>{
  const data=new Uint8Array(1048577);
  Object.defineProperties(data,{byteLength:{value:1},buffer:{get(){throw Error('본문 조회');}}});
  function wrap(bytes) {
    return new Response(new ReadableStream({start(c){c.enqueue(bytes);c.close();}}));
  }
  await assert.rejects(wrap(data).text(),RangeError);
  const small=new Uint8Array([48,49,50]);
  assert.equal(await wrap(small.subarray(1,2)).text(),'1');
  const detached=small.subarray(0);
  small.buffer.transfer();
  await assert.rejects(wrap(detached).text(),TypeError);
  await assert.rejects(wrap(new Uint16Array(1)).bytes(),TypeError);
});

test('경계와 UTF-8 문자가 잘린 multipart 응답을 다시 조립한다',async()=>{
  const form=new api.FormData();
  form.append('이름','한글📌');
  form.append('파일',new Blob([new Uint8Array([0,255,3])]),'조각.bin');
  const encoded=new Response(form);
  const pieces=await encoded.bytes();
  const response=new Response(new ReadableStream({
    start(c) {
      for (const n of pieces) c.enqueue(new Uint8Array([n]));
      c.close();
    },
  }),{headers:encoded.headers});
  const read=await response.formData();
  assert.equal(read.get('이름'),'한글📌');
  assert.equal(read.get('파일').name,'조각.bin');
  assert.deepEqual([...await read.get('파일').bytes()],[0,255,3]);
  await assert.rejects(response.formData(),TypeError);
});

test('multipart 경계 누락은 소비 전에 거절하고 본문 손상은 읽은 뒤 거절한다',async()=>{
  for (const producer of [false,true]) {
    const wrap=type=>new Response(producer?new ReadableStream({
      start(c){c.enqueue(new Uint8Array([120]));c.close();},
    }):'x',{headers:{'content-type':type}});
    const missing=wrap('multipart/form-data');
    await assert.rejects(missing.formData(),TypeError);
    assert.equal(missing.bodyUsed,false);
    assert.equal(missing.body.locked,false);
    assert.equal(await missing.text(),'x');
    const broken=wrap('multipart/form-data; boundary=ABC');
    await assert.rejects(broken.formData(),TypeError);
    assert.equal(broken.bodyUsed,true);
    await assert.rejects(broken.text(),TypeError);
  }
});
