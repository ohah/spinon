import test from 'node:test';
import assert from 'node:assert/strict';
import {invokeNative} from '../src/native.mjs';
const call=(text,signal)=>invokeNative('binding',['echo'],'echo',text,{signal});
function install(t,send) {
  assert.equal(typeof globalThis.spinonNative,'undefined');
  globalThis.spinonNative=send;
  t.after(()=>{delete globalThis.spinonNative;});
}

test('등록하지 않은 브라우저에서 전송을 시도하지 않고 대체 경로로 분기한다',async()=>{
  await assert.rejects(call('ok'),{code:'UNAVAILABLE'});
  await assert.rejects(call('\ud800'),{code:'INPUT'});
  await assert.rejects(call(1),{code:'INPUT'});
  await assert.rejects(call('x',{}),{code:'INPUT'});
  await assert.rejects(call('🌿'.repeat(16385)),{code:'LIMIT'});
  await assert.rejects(call('x',AbortSignal.abort()),{code:'CANCELLED'});
});

test('0과 다국어를 보존하고 호출 종료 후 취소를 무시한다',async t=>{
  const payload='\0🌿한글';
  const signal=new AbortController();
  const events=[];
  let waiting=true;
  install(t,(...args)=>{
    events.push(args);
    if(args[0]===0) return 42;
    if (waiting) {waiting=false;return '';}
    return 'S'+payload;
  });
  assert.equal(await call(payload,signal.signal),payload);
  signal.abort();
  assert.deepEqual(events,[[0,'binding','echo',payload],[1,42],[1,42]]);
});

test('취소 요청은 하나만 전달하고 타이머를 해제한다',async t=>{
  const controller=new AbortController(),events=[];
  install(t,(...args)=>{events.push(args);return 7;});
  const task=call('pending',controller.signal);
  controller.abort();
  controller.abort();
  await assert.rejects(task,{code:'CANCELLED'});
  await new Promise(done=>setTimeout(done,20));
  assert.deepEqual(events,[[0,'binding','echo','pending'],[2,7]]);
});

test('결과 타이머를 만들지 못해도 이미 등록한 요청을 회수한다',async t=>{
  const events=[];
  install(t,(...args)=>{events.push(args);return 7;});
  t.mock.method(globalThis,'setTimeout',()=>{throw Error('한도');});
  await assert.rejects(call('pending'),{code:'BUSY'});
  assert.deepEqual(events,[[0,'binding','echo','pending'],[2,7]]);
});
