import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { types } from 'node:util';
import { createContext, runInContext } from 'node:vm';

function source(name) {
  const raw=readFileSync(new URL('../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
  return raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
}

function session() {
  const context=createContext({performance,DOMException,isPromise:types.isPromise,setTimeout});
  const run=code=>runInContext(code,context);
  // 여기서는 단일 대상만 다룬다. 실제 노드와 상위 전파는 앱에서 대조한다.
  run(`const reports=[];
    console.error=e=>reports.push(e.name);
    const hooks=(${source('abort_facade')})(setTimeout,${source('error_events')},isPromise,
      ()=>({list(){return null},update(){},path(){return null}}),${source('input_events')});`);
  return run;
}

test('키와 포인터의 초기화 객체를 한 번 읽고 전송 뒤에도 원래 값을 보존한다',()=>{
  const run=session();
  assert.equal(run(`let seen=0;
    const init={get key(){return String(++seen)}, ctrlKey:true, isTrusted:true};
    const key=new KeyboardEvent('keydown',init);
    Object.defineProperty(key,'key',{value:'다른 값'});
    const read=Object.getOwnPropertyDescriptor(KeyboardEvent.prototype,'key').get;
    const target=new EventTarget();
    const trace=[];
    target.addEventListener('keydown',e=>{trace.push(read.call(e));throw new RangeError()});
    target.addEventListener('keydown',e=>trace.push(e.getModifierState('Control')));
    target.dispatchEvent(key) && target.dispatchEvent(key) && seen===1 && !key.isTrusted
      && trace.join()==='1,true,1,true' && reports.join()==='RangeError,RangeError'`),true);
  assert.equal(run(`const p=new PointerEvent('move',{clientX:1.5,pointerId:7});
    const points=[p];
    const event=new PointerEvent('move',{predictedEvents:points,coalescedEvents:points});
    points.pop();
    event.getCoalescedEvents().pop();
    event.getPredictedEvents().pop();
    event.getCoalescedEvents()[0]===p && event.getPredictedEvents()[0]===p`),true);
});

test('가짜 수신자와 변환 중 예외를 구별하며 잘못된 원소에서 순회를 닫는다',()=>{
  const run=session();
  for (const code of [
    'new UIEvent("x",{view:{}})',
    'new KeyboardEvent("x",{keyCode:2n})',
    'new MouseEvent("x",{relatedTarget:Object.create(EventTarget.prototype)})',
    'new PointerEvent("x",{pressure:1e50})',
    'new PointerEvent("x",{width:NaN})',
    'new PointerEvent("x",{coalescedEvents:[Object.create(PointerEvent.prototype)]})',
    'KeyboardEvent.prototype.getModifierState.call(new MouseEvent("x"),"Shift")',
    'PointerEvent.prototype.getPredictedEvents.call(new MouseEvent("x"))',
    'Object.getOwnPropertyDescriptor(MouseEvent.prototype,"button").get.call(new UIEvent("x"))',
  ]) assert.throws(()=>run(code),{name:'TypeError'},code);
  run('let closed=false; function* values(){try{ yield {}; } finally{ closed=true; }}');
  assert.throws(()=>run('new PointerEvent("p",{predictedEvents:values()})'),{name:'TypeError'});
  assert.equal(run('closed'),true);
  assert.throws(()=>run('new PointerEvent("p",{get twist(){throw new RangeError()}})'),{name:'RangeError'});
  assert.equal(run('new PointerEvent("p").getPredictedEvents().length'),0);
});

test('일반 JS 전송은 신뢰된 버튼 콜백을 호출할 수 없고 취소 신호와 함께 해제된다',()=>{
  const run=session();
  assert.equal(run(`const guard=new AbortController(), target=new EventTarget();
    let n=0;
    target.addEventListener('click',e=>{
      n++;
      if (!e.isTrusted) e.preventDefault();
    },{signal:guard.signal});
    const click=()=>new PointerEvent('click',{isTrusted:true,button:0,cancelable:true});
    const first=target.dispatchEvent(click());
    guard.abort();
    !first && target.dispatchEvent(click()) && n===1 && !reports.length`),true);
});
