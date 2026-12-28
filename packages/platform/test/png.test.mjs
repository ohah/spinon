import test from 'node:test';
import assert from 'node:assert/strict';
import {picture} from '../../cli/scripts/png/input.mjs';
import {createPngCache} from '../src/png.mjs';

const origin='https://static.example.org';
const blue=picture(48,32,[19,60,125]);
const green=picture(72,48,[10,123,86,255]);
const url=bytes=>'data:image/png;base64,'+bytes.toString('base64');
const response=(body=blue,headers={})=>new Response(body,{headers:{
  'content-type':'image/png','cache-control':'public, max-age=600, immutable',...headers,
}});
function setup(t,handler){
  const requests=[];
  t.mock.method(globalThis,'fetch',async (path,options)=>{
    assert.equal(options.credentials,'omit');
    assert.equal(options.redirect,'error');
    assert.equal(options.cache,'no-store');
    requests.push({path,signal:options.signal});
    return handler?handler(path,requests.length):response();
  });
  globalThis.Image=class {
    async decode(){
      const bytes=Buffer.from(this.src.split(',')[1],'base64');
      this.naturalWidth=bytes.readUInt32BE(16);
      this.naturalHeight=bytes.readUInt32BE(20);
    }
  };
  t.after(()=>{delete globalThis.Image;});
  return {requests,cache:createPngCache(origin)};
}

test('경로가 출처를 변경하거나 전송 한도 밖에 있으면 요청하지 않는다',async t=>{
  const {cache,requests}=setup(t);
  for(const bad of ['http://static.example.org','http://127.0.0.1','http://127.0.0.1:0',
    origin+'/','https://example.org:443','https://user@example.org','https://EXAMPLE.org',undefined]){
    assert.throws(()=>createPngCache(bad),TypeError);
  }
  assert.ok(createPngCache('http://127.0.0.1:4123'));
  for(const bad of ['a','/','//other','/../a','/./a','/a/..','/a?b','/a#b','/a%20b','/a\\b',null,origin,'/'+'a'.repeat(2048)]) {
    await assert.rejects(cache.load(bad),TypeError);
  }
  await assert.rejects(cache.load('/a',{signal:{}}),TypeError);
  await assert.rejects(cache.load('/a',{signal:AbortSignal.abort()}),{name:'AbortError'});
  assert.equal(requests.length,0);
});

test('손상된 데이터는 캐시에 들어가지 않고 재시도한 RGB와 RGBA의 원본을 돌려준다',async t=>{
  const crc=Buffer.from(blue);
  crc[crc.length-1]^=1;
  const candidates=[Buffer.alloc(0),blue.subarray(0,-1),Buffer.concat([blue,blue]),crc,
    picture(1025,1,[3,4,5]),picture(1,1025,[3,4,5]),Buffer.alloc(262145),
    ...[{extra:true},{broken:true},{filter:5},{extraRows:1},{extraRows:-1}].map(o=>picture(32,8,[6,7,8],o))];
  const images=[blue,green,picture(32,1,[19,60,125],{split:true})];
  const queue=[...candidates,...images];
  const {cache,requests}=setup(t,()=>response(queue.shift()));
  for(const _ of candidates)await assert.rejects(cache.load('/a'),TypeError);
  for(const bytes of images){
    assert.equal(await cache.load('/a'),url(bytes));
    assert.equal(await cache.load('/a'),url(bytes));
    cache.clear();
  }
  assert.equal(requests.length,candidates.length+images.length);
});

test('상태·타입·본문 한도 초과 시 읽기를 중단한다',async t=>{
  let cancelled=0;
  const stream=()=>new ReadableStream({
    pull(c){c.enqueue(new Uint8Array(4096));},cancel(){cancelled++;},
  });
  const choices=[()=>new Response(stream(),{status:404}),()=>response(stream(),{'content-type':'text/plain'}),
    ()=>response(stream(),{'content-length':'262145'}),()=>response(stream())];
  const {cache}=setup(t,()=>choices.shift()());
  for(let i=0;i<4;i++)await assert.rejects(cache.load('/a'),TypeError);
  assert.equal(cancelled,4);
});

test('공유 요청의 개별 취소, 마지막 취소, 비우기와 늦은 완료를 분리한다',async t=>{
  const tasks=[];
  const {cache,requests}=setup(t,()=>new Promise(resolve=>tasks.push(resolve)));
  const a=new AbortController(),b=new AbortController();
  const first=cache.load('/a',{signal:a.signal}),second=cache.load('/a',{signal:b.signal});
  a.abort(42);
  await assert.rejects(first,v=>v===42);
  assert.equal(requests.length,1);
  assert.equal(requests[0].signal.aborted,false);
  b.abort();
  await assert.rejects(second,{name:'AbortError'});
  assert.equal(requests[0].signal.aborted,true);
  const old=cache.load('/a');
  cache.clear();
  await assert.rejects(old,{name:'AbortError'});
  assert.equal(requests[1].signal.aborted,true);
  const latest=cache.load('/a');
  tasks[2](response(green));
  assert.equal(await latest,url(green));
  tasks[1](response());
  tasks[0](response());
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(await cache.load('/a'),url(green));
  assert.equal(requests.length,3);
});

test('한 주소에 64개까지, 진행 중인 주소는 8개까지 공유한다',async t=>{
  const {cache,requests}=setup(t,()=>new Promise(()=>{}));
  const pending=Array.from({length:64},()=>cache.load('/a'));
  await assert.rejects(cache.load('/a'),RangeError);
  for(let i=0;i<7;i++)pending.push(cache.load('/b'+i));
  await assert.rejects(cache.load('/b7'),RangeError);
  assert.equal(requests.length,8);
  cache.clear();
  for(const entry of pending)await assert.rejects(entry,{name:'AbortError'});
  assert.ok(requests.every(r=>r.signal.aborted));
});

test('재사용 조건, 남은 수명, 5분 상한과 최근 접근 순서로 캐시를 관리한다',async t=>{
  let time=0;
  t.mock.method(performance,'now',()=>time);
  const {cache,requests}=setup(t,path=>{
    const headers=({
      '/private':{'cache-control':'private, max-age=30, immutable'},
      '/none':{'cache-control':'no-store'},
      '/vary':{vary:'Origin'},'/old':{age:601},'/expires':{age:599},
    })[new URL(path).pathname];
    return response(blue,headers);
  });
  for(const path of ['/private','/none','/vary','/old','/expires']){
    await cache.load(path);
    await cache.load(path);
  }
  assert.equal(requests.length,9);
  time=1000;
  await cache.load('/expires');
  assert.equal(requests.length,10);
  cache.clear();
  for(let i=0;i<8;i++)await cache.load('/'+i);
  await cache.load('/0');
  await cache.load('/8');
  await cache.load('/0');
  await cache.load('/1');
  assert.equal(requests.length,20);
  time+=299999;
  await cache.load('/0');
  assert.equal(requests.length,20);
  time++;
  await cache.load('/0');
  assert.equal(requests.length,21);
});

test('큰 파일에서는 항목 수보다 URL 합계 한도가 먼저 적용된다',async t=>{
  const png=picture(250,250,[1,2,3,4],{raw:true});
  const {cache,requests}=setup(t,()=>response(png));
  for(const path of ['/1','/2','/3','/4','/2','/1'])assert.equal(await cache.load(path),url(png));
  assert.equal(requests.length,5);
});
