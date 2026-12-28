import test from 'node:test';
import assert from 'node:assert/strict';
import { createMemoryRouter } from 'react-router';
import { connectReactRouter } from '@spinon/router';
import { setImmediate } from 'node:timers/promises';

const slot=Symbol.for('spinon.router.receive');
const paths=['/','/feed','/feed/42','/missing','/error'];
function instance(t,loader) {
  const router=createMemoryRouter([{path:'/',children:[
    {index:true},{path:'feed',loader},{path:'feed/:id',loader},{path:'missing'},
    {path:'error',loader(){throw Error('예제 오류');}},
  ]}]);
  const errors=[];
  const options={routes:paths,links:{notFound:'/missing'},onError:e=>errors.push(e)};
  const bridge=connectReactRouter(router,options);
  t.after(()=>{bridge.close();router.dispose();});
  return {router,bridge,errors,options};
}

test('기존 React Router의 방문 키와 데이터 로더를 사용한다',async t=>{
  const seen=[];
  const {bridge,router,options,errors}=instance(t,({request,params})=>{
    seen.push([request.method,params.id,new URL(request.url).searchParams.getAll('q')]);
    return 'loaded';
  });
  assert.throws(()=>connectReactRouter(router,options),{code:'OWNER'});
  const home=bridge.current();
  assert.equal(bridge.back(),false);
  await bridge.push('/feed/42?q=1&q=2#tab');
  assert.deepEqual(seen,[['GET','42',['1','2']]]);
  assert.deepEqual(Object.values(router.state.loaderData),['loaded']);
  assert.equal(bridge.current().key,router.state.location.key);
  assert.equal(bridge.current().href,'/feed/42?q=1&q=2#tab');
  assert.equal(bridge.canBack(),true);
  await bridge.replace('/feed');
  assert.equal(bridge.back(),true);
  await setImmediate();
  assert.deepEqual(bridge.current(),home);
  assert.equal(bridge.canBack(),false);
  assert.throws(()=>bridge.push('/bad'),{code:'UNREGISTERED'});
  assert.throws(()=>bridge.link('//outside'),{code:'INVALID_URL'});
  assert.deepEqual(bridge.current(),home);
  await bridge.push('/error');
  assert.ok(router.state.errors);
  assert.equal(bridge.back(),true);
  await setImmediate();
  assert.deepEqual(bridge.current(),home);
  assert.deepEqual(errors,[]);
});

test('진행 중에는 마지막 수신 링크를 보류하고 이전 위치와 같아도 잃지 않는다',async t=>{
  const pending=Promise.withResolvers();
  const {router,bridge,errors}=instance(t,()=>pending.promise);
  const receive=globalThis[slot];
  const start=bridge.current();
  const moving=bridge.push('/feed');
  assert.equal(bridge.canBack(),false);
  assert.throws(()=>bridge.replace('/feed/42'),{code:'BUSY'});
  receive('/missing',false);
  receive('/',false);
  pending.resolve(1);
  await moving;
  await setImmediate();
  assert.equal(router.state.location.pathname,'/');
  assert.notEqual(bridge.current().key,start.key);
  assert.equal(bridge.back(),true);
  await setImmediate();
  assert.equal(bridge.current().pathname,'/feed');
  assert.equal(bridge.back(),true);
  await setImmediate();
  assert.deepEqual(bridge.current(),start);
  assert.deepEqual(errors,[]);
});

test('연결 종료가 외부 기록을 폐기하지 않고 대기 링크를 해제한다',async t=>{
  const pending=Promise.withResolvers();
  const {router,bridge,options}=instance(t,()=>pending.promise);
  const receive=globalThis[slot];
  receive('/feed',true);
  receive('/missing',false);
  bridge.close();
  bridge.close();
  assert.equal(globalThis[slot],undefined);
  assert.throws(()=>bridge.current(),{code:'CLOSED'});
  pending.resolve(1);
  await setImmediate();
  receive('/',false);
  assert.equal(router.state.location.pathname,'/feed');
  const next=connectReactRouter(router,options);
  try {
    assert.equal(next.canBack(),false);
    await router.navigate('/missing',{state:{user:true}});
    assert.throws(()=>next.push('/'),{code:'OWNER'});
  } finally { next.close(); }
});

test('앵커 처리기가 브라우저의 다른 탭과 다운로드를 가로채지 않는다',async t=>{
  const {bridge}=instance(t);
  const {href,onClick}=bridge.link('/missing');
  let count=0;
  assert.equal(href,'/missing');
  for (const flags of [{ctrlKey:true},{button:1},{currentTarget:{target:'_blank'}},
    {currentTarget:{hasAttribute:key=>key==='download'}}]) onClick({...flags,preventDefault(){count++;}});
  assert.equal(count,0);
  assert.equal(bridge.current().pathname,'/');
  onClick({button:0,preventDefault(){count++;}});
  await setImmediate();
  assert.equal(count,1);
  assert.equal(bridge.current().href,href);
  const previous=bridge.current().key;
  onClick();
  await setImmediate();
  assert.equal(bridge.current().key,previous);
});
