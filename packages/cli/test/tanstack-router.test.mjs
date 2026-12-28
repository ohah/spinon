import assert from 'node:assert/strict';
import { setImmediate } from 'node:timers/promises';
import test from 'node:test';
import { createMemoryHistory } from '@tanstack/history';
import { createRootRoute,createRoute,createRouter } from '@tanstack/react-router';
import { connectTanStackRouter,tanStackSearch } from '@spinon/router';

const slot=Symbol.for('spinon.router.receive');
function create(t,onLoad=()=>{}) {
  const history=createMemoryHistory();
  const root=createRootRoute();
  const routes=['/','/feed','/feed/42','/missing','/error'];
  const children=['/','feed','feed/$id','missing','error'].map(path=>createRoute({
    path,getParentRoute:()=>root,loaderDeps:({search})=>search,
    async loader(args) {
      await onLoad(args);
      if (path==='error') throw new Error('실패');
      return [path,args.params.id,args.deps.q,args.location.hash];
    },
  }));
  const router=createRouter({routeTree:root.addChildren(children),history,...tanStackSearch,
    isServer:false,origin:'https://spinon.invalid',scrollRestoration:false});
  const errors=[];
  const options={routes,links:{notFound:'/missing'},onError:error=>errors.push(error)};
  const bridge=connectTanStackRouter(router,options);
  t.after(()=>{bridge.close();history.destroy();});
  return {history,router,options,bridge,errors};
}
test('실제 메모리 기록의 로더와 방문 키를 복원하고 완료된 결과만 알린다',async t=>{
  const {history,router,bridge,errors,options}=create(t);
  assert.throws(()=>connectTanStackRouter(router,options),{code:'OWNER'});
  assert.equal(bridge.current(),null);
  await bridge.ready;
  const initial=bridge.current();
  const values=[];
  const stop=bridge.subscribe(()=>values.push(bridge.current()));
  assert.equal(bridge.back(),false);
  assert.equal(bridge.push('/feed/42?q=1&q=2#item'),true);
  assert.throws(()=>bridge.replace('/'),{code:'BUSY'});
  await setImmediate();
  const detail=bridge.current();
  assert.equal(detail.key,history.location.state.__TSR_key);
  assert.deepEqual(detail.data,['feed/$id','42',['1','2'],'item']);
  assert.equal(bridge.push(detail.href),false);
  assert.equal(bridge.replace('/feed'),true);
  await setImmediate();
  assert.equal(history.length,2);
  assert.equal(bridge.back(),true);
  assert.equal(bridge.back(),false);
  await setImmediate();
  assert.deepEqual(bridge.current(),initial);
  stop();stop();
  bridge.link('/feed').onClick();
  await setImmediate();
  assert.equal(bridge.current().href,'/feed');
  assert.equal(values.length,3);
  assert.deepEqual(errors,[]);
});
test('사전 로드와 수정 키가 있는 앵커 입력은 기록과 화면을 바꾸지 않는다',async t=>{
  const calls=[];
  const {bridge,history}=create(t,args=>calls.push([args.location.href,args.preload]));
  await bridge.ready;
  const initial=bridge.current();
  assert.equal(await bridge.preload('/feed?q=1&q=2#list'),true);
  assert.deepEqual(calls,[['/',false],['/feed?q=1&q=2#list',true]]);
  for (const event of [{metaKey:true},{button:2},{currentTarget:{target:'_blank'}},{defaultPrevented:true}]) {
    bridge.link('/feed').onClick({...event,preventDefault:()=>assert.fail()});
  }
  assert.equal(history.length,1);
  assert.equal(bridge.current(),initial);
  assert.throws(()=>bridge.link('//other/'),{code:'INVALID_URL'});
  assert.throws(()=>bridge.push('/feed?q=1&x=2&q=3'),{code:'INVALID_URL'});
  await assert.rejects(bridge.preload('/not-here'),{code:'UNREGISTERED'});
});
test('로더 오류를 보여 주고 한 번의 뒤로 가기로 복귀한다',async t=>{
  const {bridge,errors}=create(t);
  await bridge.ready;
  const first=bridge.current();
  bridge.push('/error');
  await setImmediate();
  assert.equal(bridge.current().status,'error');
  assert.equal(errors.length,1);
  assert.equal(errors[0].message,'실패');
  assert.equal(bridge.back(),true);
  await setImmediate();
  assert.deepEqual(bridge.current(),first);
});
test('시작 주소를 교체하고 대기 중 마지막 링크만 처리한다',async t=>{
  const gate=Promise.withResolvers();
  const {history,bridge}=create(t,args=>args.location.pathname==='/'?gate.promise:null);
  const receive=globalThis[slot];
  receive('/feed',true);
  receive('/feed/42',true);
  gate.resolve();
  await bridge.ready;
  await setImmediate();
  assert.equal(bridge.current().href,'/feed/42');
  assert.equal(history.length,1);
  receive('/feed/42',false);
  assert.equal(history.length,1);
  receive('/feed/%2e%2e/',false);
  await setImmediate();
  assert.equal(bridge.current().href,'/missing');
  assert.equal(history.length,2);
  bridge.close();bridge.close();
  assert.equal(globalThis[slot],undefined);
  receive('/feed',false);
  assert.equal(history.length,2);
  assert.equal(history.subscribers.size,0);
  assert.throws(()=>bridge.current(),{code:'CLOSED'});
});
test('이전 항목으로 돌아오거나 닫은 뒤 뒤늦은 응답을 게시하지 않는다',async t=>{
  const gate=Promise.withResolvers();
  const {bridge,history,errors}=create(t,args=>args.location.pathname==='/feed'?gate.promise:null);
  await bridge.ready;
  const seen=[];
  bridge.subscribe(()=>seen.push(bridge.current().href));
  bridge.push('/feed');
  await setImmediate();
  history.back();
  await setImmediate();
  gate.resolve();
  await setImmediate();
  assert.deepEqual(seen,['/']);
  bridge.push('/feed/42');
  bridge.close();
  await setImmediate();
  assert.deepEqual(seen,['/']);
  assert.deepEqual(errors,[]);
});

test('앱과 웹을 유지하고 모바일 코어의 지정된 개발 도구 참조만 제거한다',async()=>{
  const { readFileSync }=await import('node:fs');
  const { createRequire }=await import('node:module');
  const { hostBoundary }=await import('../src/boundary.mjs');
  const resolve=createRequire(import.meta.resolve('@tanstack/react-router')).resolve;
  const path=resolve('@tanstack/router-core').replace(/cjs\/index.cjs$/,'esm/router.js');
  const source=readFileSync(path,'utf8');
  assert.match(source,/self\.__TSR_ROUTER__/);
  for (const target of ['ios','android']) {
    const {transform}=hostBoundary('/app',target).plugin;
    const {code,map}=transform(source,path);
    assert.doesNotMatch(code,/self\.__TSR_ROUTER__/);
    assert.equal(JSON.parse(map.toString()).sourcesContent[0],source);
    assert.throws(()=>transform(source+' ',path),{code:'BUILD'});
    assert.equal(transform(source,'/app/router.js'),undefined);
  }
  assert.equal(hostBoundary('/app','web').plugin.transform(source,path),undefined);
});

test('자동 스크롤을 요청한 설정과 직렬화할 수 없는 조건을 거절한다',async t=>{
  const {router,bridge,options}=create(t);
  await bridge.ready;
  bridge.close();
  router.options.scrollRestoration=true;
  assert.throws(()=>connectTanStackRouter(router,options),{code:'ROUTES'});
  assert.throws(()=>tanStackSearch.stringifySearch({q:[1]}),TypeError);
  const raw='?__proto__=x&constructor=a&constructor=b';
  assert.equal(tanStackSearch.stringifySearch(tanStackSearch.parseSearch(raw)),raw);
  assert.equal(globalThis[slot],undefined);
});
