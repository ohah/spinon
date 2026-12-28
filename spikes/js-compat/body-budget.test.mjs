import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {ledger} from './body-ledger.mjs';

const source=['headers','streams','byob','live_bytes','binary','multipart','response_stream','fetch_objects'].map(name=>{
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  assert.ok(raw.startsWith('R"SPINONJS(') && raw.endsWith(')SPINONJS"'));
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}).join('\n');
const session=pool=>Function('globalThis','resizeBody',"'use strict';"+source+';return globalThis;')(
  {crypto:globalThis.crypto},pool.resize);
const api=session(ledger());
const {Blob,File,Request,Response,FormData}=api;
const max=8388608, limit=4096;
const url='https://example.org';
const rejects=fn=>assert.throws(fn,RangeError);

test('UTF-8 치환과 줄바꿈, 뷰 시작 위치, 크기와 반복자 정리',async()=>{
  const prefix=new Uint8Array(max-4);
  assert.equal(new Blob([prefix,'🍀']).size,max);
  assert.equal(new Blob([prefix,'한']).size,max-1);
  assert.equal(new Blob([prefix,'\ud800x']).size,max);
  assert.equal(new File([prefix,'한\r\n'],'a',{endings:'native'}).size,max);
  rejects(()=>new File([prefix,'한\r\n'],'a'));
  rejects(()=>new Blob([prefix,'🍀x']));
  const stale=new Uint8Array([0,2,3,0]);
  const view=new DataView(stale.buffer,1,2);
  const copy=new Blob({*[Symbol.iterator]() {yield view;stale.fill(9);yield 'A';}});
  assert.deepEqual(await copy.bytes(),new Uint8Array([2,3,65]));
  assert.equal(new Blob(Array(limit).fill('')).size,0);
  let closed=false,n=0;
  function* parts() {
    try { for(;;) { if(++n>limit+2) throw Error('상한 누락');yield ''; } }
    finally {closed=true;}
  }
  rejects(()=>new Blob(parts()));
  assert.ok(closed && n===limit+1);
});

test('메모리 요청과 응답은 초과 입력과 교체 실패 뒤 원본을 유지한다',async()=>{
  const large=new Uint8Array(max+1);
  const slice=new DataView(large.buffer,1,max);
  const original=new Request(url,{method:'POST',body:'기존'});
  for(const value of [large,large.buffer,'한'.repeat(2796203)]) {
    rejects(()=>new Response(value));
    rejects(()=>new Request(original,{body:value}));
  }
  assert.equal(await original.text(),'기존');
  Object.defineProperty(large,'byteLength',{value:1});
  rejects(()=>new Response(large));
  assert.equal((await new Response(slice).bytes()).length,max);
  const valid=new Request(url,{method:'POST',body:new Blob([slice])});
  assert.equal((await valid.clone().blob()).size,max);
  assert.equal((await valid.arrayBuffer()).byteLength,max);
  rejects(()=>Response.json('x'.repeat(max)));
  rejects(()=>new Response(new URLSearchParams([['a','x'.repeat(max)]])));
});

test('폼 교체와 삭제는 중복 순서를 보존하고 잘못된 변경은 반영하지 않는다',async()=>{
  const form=new FormData();
  form.append('k','1');
  form.append('x','2');
  form.append('k','3');
  const file=new File([new Uint8Array(max-7)],'한',{type:'Z'});
  rejects(()=>form.set('long',file));
  assert.deepEqual([...form],[['k','1'],['x','2'],['k','3']]);
  form.set('k',file);
  rejects(()=>form.set('x','22'));
  assert.deepEqual([...form],[['k',file],['x','2']]);
  rejects(()=>new Response(form));
  form.delete('k');
  const newlines=new FormData();
  newlines.append('n','\n'.repeat(max/2+1));
  rejects(()=>new Response(newlines));
  const quote=new FormData();
  quote.append('"'.repeat(Math.ceil(max/3)),'n');
  rejects(()=>new Response(quote));
  form.append('b',new Blob(['new']),'file');
  const parsed=await new Response(form).formData();
  assert.equal(parsed.get('x'),'2');
  assert.equal(await parsed.get('b').text(),'new');
  assert.deepEqual([...form.keys()],['x','b']);
});

test('폼 개수는 빈 항목에도 적용하고 디코딩 오류 뒤에는 본문을 사용 처리한다',async()=>{
  const form=new FormData();
  for(let i=0;i<limit;i++) form.append('','');
  rejects(()=>form.append('',''));
  rejects(()=>form.set('다름',''));
  assert.equal([...form].length,limit);
  form.set('','이름');
  assert.deepEqual([...form],[['','이름']]);
  for(const [type,text] of [
    ['application/x-www-form-urlencoded','a=1&'.repeat(limit+1)],
    ['multipart/form-data; boundary=a','--a\r\nContent-Disposition: form-data; name="x"\r\n\r\n0\r\n'.repeat(limit+1)+'--a--\r\n']
  ]) {
    const response=new Response(text,{headers:{'Content-Type':type}});
    await assert.rejects(response.formData(),RangeError);
    assert.equal(response.bodyUsed,true);
  }
});

test('세션 합계는 이전을 재사용하며 복제 실패 뒤 원본과 폼을 보존한다',async()=>{
  const pool=ledger(16,5);
  const {Blob,Request,Response,FormData}=session(pool);
  const held=new Blob(['1234']);
  const source=new Request(url,{method:'POST',body:held});
  const copied=new Response(held);
  const form=new FormData();
  form.append('k','한');
  assert.equal(pool.used(),16);
  const before=source.body;
  rejects(()=>source.clone());
  assert.equal(source.body,before);
  assert.equal(before.locked,false);
  rejects(()=>copied.clone());
  rejects(()=>held.slice(0,1));
  rejects(()=>form.set('k','한x'));
  rejects(()=>form.append('a',''));
  assert.deepEqual([...form],[['k','한']]);
  const moved=new Request(source);
  assert.ok(source.bodyUsed);
  assert.equal(pool.used(),16);
  assert.equal(await moved.text(),'1234');
  assert.equal(await copied.text(),'1234');
  assert.equal(await held.text(),'1234');
  form.set('k','z');
  assert.equal(pool.used(),14);
  form.delete('k');
  assert.equal(pool.used(),12);
  assert.equal(pool.count(),3);
  const more=held.slice(0,2);
  assert.equal(more.size,2);
  assert.equal(new Blob(['a']).size,1);
  rejects(()=>new Blob(['b']));
  assert.equal(new Blob().size,0);
  assert.equal(pool.used(),15);
  const other=session(ledger(1));
  assert.equal(new other.Blob(['y']).size,1);
});
