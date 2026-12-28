import assert from 'node:assert/strict';
import { createRouter, createMemoryHistory } from 'vue-router';
import { connectVueRouter } from '@spinon/router';
import { readFileSync,readdirSync } from 'node:fs';
import { setImmediate } from 'node:timers/promises';
import test from 'node:test';
import { hostBoundary } from '../src/boundary.mjs';

const slot=Symbol.for('spinon.router.receive');
const routes=['/','/feed','/feed/42','/missing'];
function instance(t,guard) {
  const history=createMemoryHistory();
  const pages=['/','/feed','/feed/:id','/missing'].map(path=>({path,component:{render(){}}}));
  const router=createRouter({history,routes:pages});
  if (guard) router.beforeEach(guard);
  const errors=[];
  const options={routes,links:{notFound:'/missing'},onError:error=>errors.push(error)};
  const bridge=connectVueRouter(router,options);
  t.after(()=>{bridge.close();history.destroy();});
  return {history,router,bridge,options,errors};
}

test('Vue 기록의 매개변수·검색·조각과 이전 항목의 키를 유지한다',async t=>{
  const {bridge,router,options}=instance(t);
  const observed=[];
  assert.throws(()=>bridge.current(),{code:'BUSY'});
  const stop=bridge.subscribe(location=>observed.push(location));
  const initial=await bridge.ready;
  assert.equal(initial.href,'/');
  assert.equal(initial.canBack,false);
  assert.throws(()=>connectVueRouter(router,options),{code:'OWNER'});
  assert.equal(await bridge.push('/feed/42?tag=1&tag=2#a'),true);
  const detail=bridge.current();
  assert.equal(detail.href,'/feed/42?tag=1&tag=2#a');
  assert.equal(router.currentRoute.value.params.id,'42');
  assert.deepEqual(router.currentRoute.value.query.tag,['1','2']);
  assert.equal(await bridge.push(detail.href),false);
  assert.deepEqual(bridge.current(),detail);
  assert.equal(await bridge.replace('/feed'),true);
  assert.equal(bridge.back(),true);
  assert.equal(bridge.back(),false);
  await setImmediate();
  assert.deepEqual(bridge.current(),initial);
  assert.equal(observed.length,4);
  stop();
  stop();
  bridge.link('/feed').onClick();
  await setImmediate();
  assert.equal(bridge.current().href,'/feed');
  assert.equal(observed.length,4);
  assert.throws(()=>bridge.push('//host/'),{code:'INVALID_URL'});
  assert.throws(()=>bridge.replace('/feed/43'),{code:'UNREGISTERED'});
  assert.throws(()=>bridge.link('/feed/43'),{code:'UNREGISTERED'});
});

test('가드 취소와 예외 후 시작 주소로 다시 이동할 수 있다',async t=>{
  let reject=true;
  const {bridge,errors}=instance(t,to=>{
    if (to.path==='/feed' && reject) return false;
    if (to.path==='/missing') throw Error('guard');
  });
  const first=await bridge.ready;
  assert.equal(await bridge.push('/feed'),false);
  assert.deepEqual(bridge.current(),first);
  await assert.rejects(bridge.replace('/missing'),/guard/);
  assert.equal(errors.length,1);
  assert.equal(bridge.canBack(),false);
  reject=false;
  assert.equal(await bridge.push('/feed'),true);
  assert.equal(bridge.current().canBack,true);
});

test('첫 이동 중 마지막 수신을 교체하고 종료 때 대기 수신과 구독을 끊는다',async t=>{
  const wait=Promise.withResolvers();
  const {bridge}=instance(t,to=>to.path==='/feed'?wait.promise:undefined);
  const receive=globalThis[slot];
  receive('/unknown',true);
  receive('/feed/42',true);
  await bridge.ready;
  await setImmediate();
  assert.equal(bridge.current().href,'/feed/42');
  assert.equal(bridge.canBack(),false);
  receive('/feed',false);
  assert.throws(()=>bridge.push('/missing'),{code:'BUSY'});
  receive('/missing',false);
  bridge.close();
  wait.resolve(true);
  await setImmediate();
  assert.equal(globalThis[slot],undefined);
  assert.throws(()=>bridge.current(),{code:'CLOSED'});
});

test('거절된 첫 이동이 수신자를 남기지 않는다',async t=>{
  const {bridge}=instance(t,()=>false);
  await assert.rejects(bridge.ready,{code:'ROUTES'});
  assert.equal(globalThis[slot],undefined);
});

test('기기용 Vue Router의 고정 ESM에서만 브라우저 판정을 바꾸고 지도를 보존한다',()=>{
  const directory=new URL('../node_modules/vue-router/dist/',import.meta.url);
  const source=new URL(readdirSync(directory).find(name=>/^devtools-.*\.mjs$/.test(name)),directory);
  const text=readFileSync(source,'utf8');
  const plugin=(platform,framework)=>hostBoundary('/tmp/app',platform,false,null,framework).plugin;
  for (const platform of ['ios','android']) {
    const {code,map}=plugin(platform,'vue').transform(text,source.pathname);
    assert.equal(code,text.replace('typeof document !== "undefined"','false'));
    assert.equal(JSON.parse(map.toString()).sourcesContent[0],text);
    assert.throws(()=>plugin(platform,'vue').transform(text+' ',source.pathname),{code:'BUILD'});
  }
  assert.equal(plugin('web','vue').transform(text,source.pathname),undefined);
  assert.equal(plugin('android','svelte').transform(text,source.pathname),undefined);
});
