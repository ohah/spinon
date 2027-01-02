// 모바일에 들어가는 이벤트 코드를 그대로 실행한다. 문서와 스타일 계산은 Rust 검사와 실제 앱에서 확인한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {createContext,runInContext} from 'node:vm';

const read=path=>readFileSync(new URL('../../../'+path,import.meta.url),'utf8');
const json=path=>JSON.parse(read('tests/fixtures/css/'+path));

function setup(){
  const errors=[];
  const context=createContext({performance,DOMException,console:{error:error=>errors.push(error)}});
  const install=name=>{
    const match=read('native/v8/src/spinon_'+name+'.inc').trim().match(/^R"SPINONJS\(([\s\S]+)\)SPINONJS"$/);
    return runInContext(match[1],context);
  };
  const targets=new Map();
  let parent;
  const nodes=EventTarget=>{
    parent=new EventTarget();
    for(const id of [7,9])targets.set(id,new EventTarget());
    return {update(){},element:id=>targets.get(id),key:node=>node===parent?3:node===targets.get(7)?7:0,path:node=>node===targets.get(7)?[node,parent]:[node]};
  };
  const hooks=install('abort_facade')(()=>{},()=>{},null,nodes,install('input_events'));
  return {context,send:hooks[2],connected:targets.get(7),detached:targets.get(9),parent,errors};
}

test('TransitionEvent의 생성자와 프로퍼티가 Chrome과 같다',()=>{
  const shapes=json('c24/transition-event-shapes.json');
  const {idl}=json('references/root-html-transition-events.json');
  assert.equal(shapes.length,idl.length);
  const {context}=setup();
  // 재생 중인 애니메이션 객체와 가상 요소 객체는 지원하지 않는다.
  const supported=text=>text.split(',').filter(name=>!['animation','pseudoTarget'].includes(name)).join();
  for(const [index,source] of shapes.entries()){
    let actual;
    try{ actual=String(runInContext(source,context)); }
    catch(error){ actual=error.name; }
    assert.equal(actual,supported(idl[index]),source);
  }
});

test('스타일 계산이 보낸 단계는 신뢰하는 이벤트로 조상까지 전파하고 분리된 요소에서 멈춘다',()=>{
  const {context,send,connected,detached,parent,errors}=setup();
  const Original=context.TransitionEvent;
  context.TransitionEvent=class {constructor(){throw Error('앱의 생성자');}};
  const rows=[];
  const record=event=>{
    assert.ok(event instanceof Original);
    rows.push([event.type,event.propertyName,event.elapsedTime,event.pseudoElement,event.eventPhase,
      event.isTrusted,event.bubbles,event.cancelable,event.composed].join());
  };
  for(const type of ['transitionrun','transitionstart','transitionend','transitioncancel']){
    for(const target of [connected,detached,parent])target.addEventListener(type,record);
  }
  const failure=Error('앱의 처리기');
  connected.addEventListener('transitionend',()=>{throw failure;});
  send(undefined,7,0,0,'width',0);
  send(undefined,7,1,1,'--n',.1);
  send(undefined,7,2,2,'opacity',.2);
  send(undefined,9,3,0,'opacity',.05);
  const flags='true,true,true,false';
  assert.deepEqual(rows,[
    'transitionrun,width,0,,2,'+flags,'transitionrun,width,0,,3,'+flags,
    'transitionstart,--n,0.1,::before,2,'+flags,'transitionstart,--n,0.1,::before,3,'+flags,
    'transitionend,opacity,0.2,::after,2,'+flags,'transitionend,opacity,0.2,::after,3,'+flags,
    'transitioncancel,opacity,0.05,,2,'+flags,
  ]);
  assert.deepEqual(errors,[failure]);
});

test('어댑터의 처리기는 요소마다 DOM 리스너 다음에 부르고 전파 중단을 따른다',()=>{
  const {send,connected,parent}=setup();
  const rows=[];
  let stop=()=>{};
  connected.addEventListener('transitionend',()=>rows.push('자식 리스너'));
  parent.addEventListener('transitionend',()=>rows.push('부모 리스너'));
  const handler=(key,value,height,event)=>{
    assert.deepEqual([value,height],[undefined,undefined]);
    assert.equal(event.target,connected);
    assert.equal(event.currentTarget,key===7?connected:parent);
    rows.push(key);
    stop(key,event);
  };
  const run=()=>{ send(handler,7,2,0,'width',.2); return rows.splice(0); };
  assert.deepEqual(run(),['자식 리스너',7,'부모 리스너',3]);
  stop=(key,event)=>event.stopPropagation();
  assert.deepEqual(run(),['자식 리스너',7]);
  stop=()=>{};
  connected.addEventListener('transitionend',event=>event.stopImmediatePropagation());
  assert.deepEqual(run(),['자식 리스너']);
  // 처리기의 예외는 프레임의 오류로 남기도록 호출자에게 전달한다.
  const failure=Error('앱의 처리기');
  send(()=>{throw failure;},9,2,0,'width',.2);
  assert.throws(()=>send(()=>{throw failure;},7,0,0,'width',0),error=>error===failure);
});
