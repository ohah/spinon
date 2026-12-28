import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const sources=['headers','streams','byob','live_bytes','binary','multipart','response_stream','fetch_objects','network_facade'];
const code=sources.map(name=>{
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}).join('\n');

function channel() {
  const scope={crypto:globalThis.crypto};
  const cancelled=[], ids=[];
  const reply=Function('globalThis','submitNetwork','cancelNetwork',"'use strict';"+code)(
    scope,id=>!!ids.push(id),id=>cancelled.push(id));
  const url='https://example.org/test';
  const request=init=>scope.fetch(url,init);
  const head=id=>reply(id,JSON.stringify({status:200,url,empty:false}),new Uint8Array());
  const open=init=>{const p=request(init); head(ids.at(-1)); return p;};
  return {open,request,head,ids,cancelled,reply,
    push:(...list)=>reply(1,'+',Uint8Array.from(list)),end:()=>reply(1,'.',new Uint8Array())};
}

test('도착 전 BYOB 대기와 잘린 뷰, 순차·동시 요청, EOF를 구분한다',async()=>{
  const {open,push,end}=channel();
  const body=(await open()).body;
  const reader=body.getReader({mode:'byob'});
  const buffer=new Uint8Array(8).fill(7);
  const request=reader.read(new Uint16Array(buffer.buffer,2,2),{min:2});
  const other=reader.read(new DataView(new ArrayBuffer(4)),{min:3});
  assert.equal(buffer.byteLength,0);
  let done=false;
  request.then(()=>done=true);
  push(1,2,3);
  await Promise.resolve();
  assert.equal(done,false);
  push(4,5,6);
  const first=await request;
  assert.equal(first.done,false);
  assert.deepEqual([...new Uint8Array(first.value.buffer)],[7,7,1,2,3,4,7,7]);
  end();
  const partial=await other;
  assert.equal(partial.done,true);
  assert.equal(partial.value.byteLength,2);
  assert.equal(partial.value.getUint16(0),0x0506);
  const eof=await reader.read(new Uint8Array(2));
  assert.ok(eof.done && !eof.value.length);
  await reader.closed;
});

test('일부만 도착한 읽기를 해제하면 다음 독자가 그 바이트부터 읽는다',async()=>{
  const {open,push,end}=channel();
  const body=(await open()).body;
  const reader=body.getReader({mode:'byob'});
  const request=reader.read(new Uint32Array(1));
  push(7,9);
  reader.releaseLock();
  await assert.rejects(request,TypeError);
  const next=body.getReader();
  assert.deepEqual([...(await next.read()).value],[7,9]);
  end();
  assert.ok((await next.read()).done);
});

test('두 갈래의 서로 다른 독자는 분리된 바이트를 받는다',async()=>{
  const {open,push,end}=channel();
  const original=await open();
  const copy=original.clone();
  const left=original.body.getReader({mode:'byob'});
  const a=left.read(new Uint8Array(3),{min:3});
  const b=copy.text();
  push(65);
  push(66,67,68);
  const result=await a;
  result.value[0]=90;
  end();
  assert.equal(await b,'ABCD');
  assert.deepEqual([...(await left.read(new Uint8Array(2))).value],[68]);
  assert.equal((await left.read(new Uint8Array(1))).done,true);
});

test('본문 중 취소는 한 번만 전송하고 늦은 조각과 종료는 무시한다',async()=>{
  const {open,push,end,cancelled}=channel();
  const reason={}, controller=new AbortController();
  const response=await open({signal:controller.signal});
  const reader=response.body.getReader({mode:'byob'});
  const pending=reader.read(new Uint8Array(4),{min:4});
  push(1);
  controller.abort(reason);
  push(2,3,4);
  end();
  await assert.rejects(pending,e=>e===reason);
  await assert.rejects(reader.closed,e=>e===reason);
  const second=await open();
  await second.body.cancel();
  await second.body.cancel();
  assert.deepEqual(cancelled,[1,2]);
});

test('슬롯은 완료나 취소까지 유지하고 본문 중 실패를 fetch 이행 후에 전달한다',async()=>{
  const {open,request,reply,ids}=channel();
  const responses=await Promise.all(Array.from({length:8},()=>open()));
  await assert.rejects(request(),TypeError);
  const first=responses[0].text();
  reply(1,'',new Uint8Array());
  await assert.rejects(first,TypeError);
  const p=request();
  assert.equal(ids.at(-1),9);
  reply(9,'',new Uint8Array());
  await assert.rejects(p,TypeError);
});

test('정렬할 수 없는 마지막 조각과 초과 바이트를 거절한다',async()=>{
  const {open,push,end,reply}=channel();
  const reader=(await open()).body.getReader({mode:'byob'});
  const read=reader.read(new Uint32Array(2));
  push(1);
  end();
  await assert.rejects(read,TypeError);
  await assert.rejects(reader.closed,TypeError);
  const bytes=(await open()).bytes();
  reply(2,'+',new Uint8Array(1048576));
  reply(2,'+',new Uint8Array(1));
  await assert.rejects(bytes,TypeError);
});
