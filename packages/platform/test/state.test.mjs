import {test} from 'node:test';
import assert from 'node:assert/strict';
import {getPlatformState,subscribePlatformState} from '../src/index.mjs';
const state=Symbol.for('spinon.platform.state');
const notify=Symbol.for('spinon.platform.notify');

function setup(t) {
  for (const key of [state,notify]) {
    assert.ok(!Object.hasOwn(globalThis,key));
    t.after(()=>{delete globalThis[key];});
  }
  const write=(active,top=63000)=>{
    globalThis[state]=[1,'ios',active,top,0,34000,0,0];
    globalThis[notify]?.();
  };
  write(true);
  return write;
}
test('첫 읽기와 변경 시점의 불변 객체는 값이 같으면 동일하다',t=>{
  const write=setup(t);
  const first=getPlatformState();
  assert.ok(Object.isFrozen(first) && Object.isFrozen(first.safeArea));
  assert.deepEqual(first,{platform:'ios',active:true,safeArea:{top:63,right:0,bottom:34,left:0},keyboardHeight:0});
  const seen=[];
  const stop=subscribePlatformState(value=>seen.push(value));
  write(true);
  assert.equal(first,getPlatformState());
  assert.equal(seen.length,0);
  write(false,24048);
  assert.equal(seen[0].safeArea.top,24.048);
  write(false,24048);
  assert.equal(seen.length,1);
  stop();stop();
  write(true);
  assert.equal(globalThis[notify],undefined);
  assert.equal(getPlatformState().active,true);
  assert.equal(seen.length,1);
});
test('같은 함수를 두 번 등록하고 전달 중 개별 구독을 종료한다',t=>{
  const write=setup(t);
  let calls=0;
  const run=()=>{calls++;end();};
  const keep=subscribePlatformState(run);
  const end=subscribePlatformState(run);
  write(false);write(true);
  assert.equal(calls,2);
  keep();
  assert.equal(globalThis[notify],undefined);
});
test('한 수신자의 실패를 다음 작업에 보고하고 남은 수신자도 호출한다',t=>{
  const write=setup(t);
  const queued=[];
  t.mock.method(globalThis,'queueMicrotask',fn=>queued.push(fn));
  const a=subscribePlatformState(()=>{throw Error('예외');});
  const seen=[];
  const b=subscribePlatformState(value=>seen.push(value));
  write(false);
  assert.equal(seen[0].active,false);
  assert.equal(queued.length,1);
  assert.throws(queued[0],/예외/);
  a(); b();
});
test('등록하지 않은 호스트와 알 수 없는 형식, 음수와 소수, 중복 소유를 거부한다',t=>{
  assert.throws(getPlatformState,/platformEvents/);
  assert.throws(()=>subscribePlatformState(null),TypeError);
  const write=setup(t);
  for (const row of [[2,'ios',true,0,0,0,0,0],[1,'web',true,0,0,0,0,0],
      [1,'ios','a',0,0,0,0,0],[1,'android',true,0,0,0,0,-1],[1,'ios',true,0,0,0,0,0.5],[]]) {
    globalThis[state]=row;
    assert.throws(getPlatformState,/platformEvents/);
  }
  write(true);
  const prior=globalThis[notify]=()=>{};
  assert.throws(()=>subscribePlatformState(()=>{}),/기존/);
  assert.equal(globalThis[notify],prior);
});
