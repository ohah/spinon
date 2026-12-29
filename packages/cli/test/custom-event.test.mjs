import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {runInNewContext} from 'node:vm';

// 문서 노드와 작업 예약만 대체한다. 신뢰 표지와 전송은 모바일 V8 코드로 검사한다.
function session() {
  const source = name => {
    const path = new URL('../../../native/v8/src/spinon_'+name+'.inc',import.meta.url);
    return readFileSync(path,'utf8').match(/^R"SPINONJS\(([\s\S]+)\)SPINONJS"\s*$/)[1];
  };
  const context = {DOMException,performance,console};
  const load = code => runInNewContext(code,context);
  const bind = load(source('abort_facade'));
  const errors = load(source('error_events')), inputs = load(source('input_events'));
  let button;
  const [,activate] = bind(()=>{},errors,()=>false,Target=>{
    button = new Target();
    return {activationTarget:id=>id>0?button:null,update(){},path:obj=>obj===button?[button]:null};
  },inputs);
  return {button,activate,Event:context.Event,CustomEvent:context.CustomEvent};
}

test('전송 도중에는 앱이 초기화할 수 없고 전송이 끝나면 신뢰와 취소가 해제된다',()=>{
  const {button,activate}=session();
  let event,called=0;
  button.addEventListener('click',e=>{
    event=e;
    e.cancelBubble=true;
    e.returnValue=false;
    e.initEvent('changed');
  });
  activate(1,()=>called++);
  assert.equal(called,1);
  assert.equal(event.type,'click');
  assert.equal(event.srcElement,button);
  assert.equal(event.isTrusted,true);
  assert.equal(event.defaultPrevented,true);
  assert.equal(event.cancelBubble,false);
  event.initEvent('changed');
  assert.equal(event.type,'changed');
  assert.equal(event.isTrusted,false);
  assert.equal(event.defaultPrevented,false);
  assert.equal(event.composed,true);
  assert.equal(event.srcElement,button);
});

test('사용자 데이터는 전송 중 유지하고 변환이 실패하면 이전 값을 보존한다',()=>{
  const {button,CustomEvent}=session();
  const value={};
  const event=new CustomEvent('data',{detail:value,cancelable:true});
  const log=[];
  button.addEventListener('data',e=>{
    e.initCustomEvent('other',false,false,{});
    e.returnValue=false;
    log.push(e.type,e.detail,e.returnValue);
  },{passive:true});
  assert.equal(button.dispatchEvent(event),true);
  assert.deepEqual(log,['data',value,true]);
  assert.throws(()=>event.initCustomEvent(Symbol(),true,true,0),{name:'TypeError'});
  assert.equal(event.detail,value);
  event.initEvent('other');
  assert.equal(event.detail,value);
  event.initCustomEvent('reset');
  assert.equal(event.detail,null);
});

test('취소, 전파 중단과 초기화는 사용자가 덮어쓴 공개 메서드를 우회한다',()=>{
  const {button,CustomEvent,Event}=session();
  const event=new CustomEvent('one',{cancelable:true});
  let overrides=0;
  event.preventDefault=event.stopPropagation=event.initEvent=()=>overrides++;
  event.returnValue=0;
  event.returnValue=true;
  event.cancelBubble=true;
  event.cancelBubble=false;
  assert.equal(event.defaultPrevented,true);
  assert.equal(event.cancelBubble,true);
  event.initCustomEvent('two',true,false,0);
  assert.equal(event.returnValue,true);
  assert.equal(event.cancelBubble,false);
  assert.equal(event.detail,0);
  assert.equal(overrides,0);
  assert.throws(()=>event.initCustomEvent.call(new Event('x'),'test'),{name:'TypeError'});
  assert.equal(button.dispatchEvent(event),true);
});

test('잘못된 사전에서도 이름을 먼저 한 번만 변환한다',()=>{
  const {CustomEvent,Event}=session();
  for(const Ctor of [Event,CustomEvent]){
    let reads=0;
    const name={toString(){reads++;throw new RangeError();}};
    assert.throws(()=>new Ctor(name,1),{name:'RangeError'});
    assert.equal(reads,1);
  }
});

test('승인한 클릭의 취소와 수명은 어댑터와 DOM 리스너가 공유한다',()=>{
  const {button,activate}=session();
  let seen,calls=0;
  button.addEventListener('click',e=>{seen=e;e.preventDefault();});
  activate(21,(id,value,height,event)=>{
    calls++;
    assert.equal(id,21);
    assert.equal(value,undefined);
    assert.equal(height,undefined);
    assert.equal(event,seen);
    assert.equal(event.defaultPrevented,true);
    assert.equal(event.currentTarget,button);
    assert.equal(event.eventPhase,2);
    assert.equal(event.isTrusted,true);
    assert.throws(()=>button.dispatchEvent(event),{name:'InvalidStateError'});
  });
  assert.equal(seen.currentTarget,null);
  assert.equal(seen.eventPhase,0);
  assert.equal(seen.composedPath().length,0);
  assert.equal(button.dispatchEvent(seen),false);
  assert.equal(seen.isTrusted,false);
  assert.equal(calls,1);
});

test('중단한 클릭과 실패한 처리기 뒤에 다음 입력을 전달한다',()=>{
  const {button,activate}=session();
  let calls=0,failed;
  button.addEventListener('click',e=>e.stopImmediatePropagation(),{once:true});
  activate(1,()=>calls++);
  assert.equal(calls,0);
  assert.throws(()=>activate(1,(_id,_value,_height,event)=>{
    failed=event;
    throw Error('처리기 실패');
  }),/처리기 실패/);
  assert.equal(failed.currentTarget,null);
  assert.equal(failed.eventPhase,0);
  activate(1,()=>calls++);
  assert.equal(calls,1);
});
