import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import {ledger} from './body-ledger.mjs';

const sources=['headers','streams','byob','live_bytes','binary','multipart','response_stream','fetch_objects','network_facade'];
const code=sources.map(name=>{
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}).join('\n');

function channel(pool=ledger()) {
  const scope={crypto:globalThis.crypto};
  const cancelled=[], ids=[], sent=[];
  const reply=Function('globalThis','submitNetwork','cancelNetwork','resizeBody',"'use strict';"+code)(
    scope,(id,meta,bytes)=>{ids.push(id);sent.push({id,meta,bytes});return true;},id=>cancelled.push(id),pool.resize);
  const url='https://example.org/test';
  const request=init=>scope.fetch(url,init);
  const head=id=>reply(id,JSON.stringify({status:200,url,empty:false}),new Uint8Array());
  const open=init=>{const p=request(init); head(ids.at(-1)); return p;};
  return {open,request,head,ids,cancelled,reply,scope,sent,url,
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

const next=()=>new Promise(resolve=>setImmediate(resolve));
const post=body=>({method:'POST',duplex:'half',body});

test('요청을 넘길 때만 이전하고 복제한 본문의 바이트는 분리한다',async()=>{
  const {scope:{ReadableStream,Request},url}=channel();
  const source=new ReadableStream({start(c){c.enqueue(new Uint8Array([65,66]));c.close();}});
  for(const opts of [{duplex:undefined},{duplex:'full'},{method:'GET'},{keepalive:true},{mode:'no-cors'}]){
    assert.throws(()=>new Request(url,{...post(source),...opts}),TypeError);
    assert.equal(source.locked,false);
  }
  const r=new Request(url,post(source));
  assert.equal(r.body,source);
  assert.equal(r.duplex,'half');
  assert.equal(await new Request(r,{body:'new'}).text(),'new');
  const copy=r.clone(), moved=new Request(r);
  assert.ok(source.locked && r.body.locked && r.bodyUsed && !moved.bodyUsed);
  assert.throws(()=>new Request(r),TypeError);
  const reader=copy.body.getReader();
  (await reader.read()).value[0]=70;
  assert.equal(await moved.text(),'AB');
  assert.equal((await reader.read()).done,true);
});

test('요청 본문은 한 번 요청할 때마다 한 조각만 넘기고 끝난 뒤 헤더를 받는다',async()=>{
  const {scope,request,head,reply,sent,end,cancelled}=channel();
  let count=0;
  const body=new scope.ReadableStream({pull(c){
    if (++count===3) c.close();
    else c.enqueue(new Uint8Array([count]));
  }},{highWaterMark:0});
  const result=request(post(body));
  assert.equal(JSON.parse(sent[0].meta).stream,true);
  await next();
  assert.equal(count,0);
  for(let i=1;i<=3;i++){
    reply(1,'?');
    await next();
    assert.equal(count,i);
    assert.equal(sent[i].meta,i===3?'.':'+');
    assert.deepEqual([...sent[i].bytes],i===3?[]:[i]);
  }
  head(1);
  end();
  assert.equal(await (await result).text(),'');
  assert.deepEqual(cancelled,[]);
});

test('요청 중단·생산 오류·중복 요청·조기 응답은 한 번만 취소한다',async()=>{
  for(const kind of ['abort','early','duplicate','invalid','failed','large','limit','foreign']){
    const {scope,request,head,reply,sent,cancelled}=channel();
    const signal=new AbortController(), reason={};
    let cancel,count=0;
    const body=new scope.ReadableStream({pull(c){
      if(kind==='invalid') c.enqueue('bad');
      if(kind==='failed') c.error(reason);
      if(kind==='large') c.enqueue(new Uint8Array(1048577));
      if(kind==='limit') c.enqueue(new Uint8Array(++count===1?1048576:1));
    },cancel(e){cancel=e;}},{highWaterMark:0});
    const result=request({...post(body),signal:signal.signal});
    const rejected=assert.rejects(result,e=>kind==='abort'?e===reason:e instanceof TypeError);
    reply(1,'?');
    if(kind==='abort') signal.abort(reason);
    if(kind==='duplicate') reply(1,'?');
    if(kind==='early') head(1);
    if(kind==='foreign') reply(1,'');
    if(kind==='limit') {await next();reply(1,'?');}
    await rejected;
    reply(1,'?');
    head(1);
    await next();
    assert.deepEqual(cancelled,[1]);
    if(kind!=='failed') assert.ok(kind==='abort'?cancel===reason:cancel instanceof TypeError);
    assert.equal(sent.length,kind==='limit'?2:1);
  }
});

test('빈 조각도 송신 한도에 포함한다',async()=>{
  const {scope,request,reply,sent,cancelled}=channel();
  const body=new scope.ReadableStream({pull(c){c.enqueue(new Uint8Array());}},{highWaterMark:0});
  const rejected=assert.rejects(request(post(body)),TypeError);
  for(let i=0;i<=4096;i++){
    reply(1,'?');
    await next();
  }
  await rejected;
  assert.equal(sent.length,4097);
  assert.deepEqual(cancelled,[1]);
});

test('수신 바이트가 세션 한도에 닿으면 읽기를 거절하고 네트워크를 정리한다',async()=>{
  const pool=ledger(2);
  const {open,push,cancelled}=channel(pool);
  const reader=(await open()).body.getReader();
  push(1,2);
  const value=await reader.read();
  assert.deepEqual([...value.value],[1,2]);
  push(3);
  await assert.rejects(reader.read(),RangeError);
  await assert.rejects(reader.closed,RangeError);
  assert.equal(pool.used(),2);
  assert.deepEqual(cancelled,[1]);
});

test('복제 대기열 두 개 중 한 곳의 공간만 있으면 양쪽을 함께 거절한다',async()=>{
  const pool=ledger(4);
  const {open,push,cancelled}=channel(pool);
  const result=await open();
  const twin=result.clone();
  const both=[result.bytes(),twin.bytes()];
  push(1,2);
  const values=await Promise.allSettled(both);
  assert.equal(values.length,2);
  assert.ok(values.every(x=>x.status==='rejected' && x.reason instanceof RangeError));
  assert.equal(pool.used(),2);
  assert.deepEqual(cancelled,[1]);
});
