import {test} from 'node:test';
import assert from 'node:assert/strict';
import {platformButton,subscribePlatformAction} from '../src/index.mjs';
const key=Symbol.for('spinon.platform.action');
test('JS 호출은 대체 결과만 전달하고 중복 수신자를 각각 해제한다',()=>{
  const log=[];
  const run=v=>log.push(v);
  assert.throws(()=>subscribePlatformAction(false),TypeError);
  assert.throws(()=>platformButton('photo'),TypeError);
  const off=subscribePlatformAction(run), end=subscribePlatformAction(run);
  const c=platformButton('camera');
  assert.equal(c.id,'spinon-camera-permission');
  c.onClick();
  off();off();
  assert.equal(platformButton('selection').id,'spinon-haptic-selection');
  platformButton('selection').onClick();
  for(const pair of [[0,4],[1,3],[2,1],[2,0],[2,6],[2,'3'],['2',3]]) globalThis[key](...pair);
  for(const pair of [[1,1],[2,3],[2,4],[2,5]]) globalThis[key](...pair);
  end();
  c.onClick();
  assert.ok(log.every(Object.isFrozen));
  assert.deepEqual(log.map(x=>x.action+' '+x.status),[
    'camera unavailable','camera unavailable','selection unavailable','selection requested',
    'camera granted','camera denied','camera restricted']);
  assert.equal(Object.hasOwn(globalThis,key),false);
});
test('기존 구독자를 덮어쓰거나 다른 소유자의 함수를 지우지 않는다',()=>{
  globalThis[key]=1;
  assert.throws(()=>subscribePlatformAction(()=>{}));
  assert.equal(globalThis[key],1);
  delete globalThis[key];
  const off=subscribePlatformAction(()=>{});
  Object.defineProperty(globalThis,key,{value:2,configurable:true});
  off();
  assert.equal(globalThis[key],2);
  delete globalThis[key];
});
