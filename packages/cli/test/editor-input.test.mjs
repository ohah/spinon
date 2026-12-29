// 실제 호스트에 들어가는 두 JS 함수를 사용한다. 문서 탐색과 OS 입력은 별도 앱에서 검증한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {createContext,runInContext} from 'node:vm';

function setup(){
  const context=createContext({performance,DOMException,console});
  const install=name=>{
    const src=readFileSync(new URL('../../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
    const match=src.match(/^R"SPINONJS\(([\s\S]+)\)SPINONJS"$/);
    assert.ok(match);
    return runInContext(match[1],context);
  };
  let target,parent;
  const nodes=EventTarget=>{
    target=new EventTarget();
    parent=new EventTarget();
    return {
      path:node=>[node,parent],update(){},
      editor:id=>id===42?{target,composing:true}:null,
      activationTarget:()=>null,
    };
  };
  const [,send]=install('abort_facade')(null,()=>{},null,nodes,install('input_events'));
  return {context,send,target,parent};
}

test('InputEvent는 생성 시 값을 복사하고 지원하지 않는 초기화와 잘못된 수신자를 거부한다',()=>{
  const {context:{InputEvent,UIEvent}}=setup();
  const fields={data:'한',inputType:'insertCompositionText',isComposing:1,targetRanges:[]};
  const event=new InputEvent('input',fields);
  fields.data=null;
  fields.isComposing=false;
  fields.targetRanges.push({});
  assert.ok(event instanceof UIEvent);
  assert.equal(event.data,'한');
  assert.equal(event.inputType,'insertCompositionText');
  assert.equal(event.isComposing,true);
  assert.equal(event.dataTransfer,null);
  assert.equal(event.isTrusted,false);
  assert.notEqual(event.getTargetRanges(),event.getTargetRanges());
  assert.equal(event.getTargetRanges().length,0);
  const bad={name:'TypeError'};
  for(const init of [fields,{dataTransfer:{}},{inputType:Symbol()},{targetRanges:null}]){
    assert.throws(()=>new InputEvent('input',init),bad);
  }
  assert.throws(()=>new InputEvent(),bad);
  assert.throws(()=>event.getTargetRanges.call(new UIEvent('input')),bad);
  assert.throws(()=>Object.getOwnPropertyDescriptor(InputEvent.prototype,'data').get.call({}),bad);
});

test('빈 문자열 편집은 원래 생성자를 사용하고 처리기 예외 뒤에 전송 상태를 해제한다',()=>{
  const {context,send,target,parent}=setup();
  const Original=context.InputEvent;
  context.InputEvent=class {constructor(){throw Error('앱의 생성자');}};
  const calls=[];
  let saved;
  parent.addEventListener('input',e=>calls.push(e.isTrusted),true);
  const failure=Error('편집 실패');
  const change=(id,value,height,event)=>{
    assert.deepEqual([id,value,height],[42,'',undefined]);
    assert.ok(event instanceof Original);
    assert.equal(event.target,target);
    assert.equal(event.currentTarget,target);
    assert.equal(event.data,null);
    assert.equal(event.inputType,'');
    assert.equal(event.isComposing,true);
    assert.equal(event.cancelable,false);
    saved=event;
    throw failure;
  };
  send(43,change,'');
  assert.throws(()=>send(42,change,''),e=>e===failure);
  assert.equal(saved.eventPhase,0);
  assert.equal(saved.currentTarget,null);
  assert.equal(saved.composedPath().length,0);
  assert.equal(target.dispatchEvent(saved),true);
  assert.deepEqual(calls,[true,false]);
});

test('상위 캡처가 막은 편집은 앱에 도달하지 않고 다음 편집은 한 번만 도달한다',()=>{
  const {send,parent}=setup();
  const seen=[];
  const change=(_id,value)=>seen.push(value);
  parent.addEventListener('input',e=>e.stopPropagation(),{capture:true,once:true});
  send(42,change,'첫째');
  send(42,change,'둘째');
  assert.deepEqual(seen,['둘째']);
});
