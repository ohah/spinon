// 실제 호스트에 들어가는 두 JS 함수를 사용한다. 문서 탐색과 OS 입력은 별도 앱에서 검증한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {createContext,runInContext} from 'node:vm';

function setup({moved=false,busy=()=>false,report=console.error}={}){
  const context=createContext({performance,DOMException,console:{error:report}});
  const tasks=[];
  function queue(fn){
    if(busy())throw RangeError('full');
    tasks.push(fn);
  }
  const install=name=>{
    const src=readFileSync(new URL('../../../native/v8/src/spinon_'+name+'.inc',import.meta.url),'utf8').trim();
    const match=src.match(/^R"SPINONJS\(([\s\S]+)\)SPINONJS"$/);
    assert.ok(match);
    return runInContext(match[1],context);
  };
  let target,parent,notify;
  const nodes=(EventTarget,listeners,selection)=>{
    notify=selection;
    target=new EventTarget();
    parent=new EventTarget();
    return {
      path:node=>[node,parent],update(){},
      editor:id=>id===42?{target,composing:true,moved}:null,
      activationTarget:()=>null,
    };
  };
  const [,send]=install('abort_facade')(queue,()=>{},null,nodes,install('input_events'));
  return {context,send,target,parent,notify,tasks};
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

test('선택 변경은 대상마다 하나씩 대기하고 전송 도중의 새 요청은 다음 작업에 남긴다',()=>{
  const {context,send,target,parent,notify,tasks}=setup();
  const other=new context.EventTarget();
  const seen=[];
  let first;
  for(const t of [target,other]){
    for(const kind of ['selectionchange','select']){
      t.addEventListener(kind,e=>{
        seen.push([t===target?'a':'b',e.type,e.isTrusted,e.cancelable,e.bubbles,e.composed]);
        if(!first){
          first=e;
          send(42,null,false);
          send(42,null,false);
        }
      });
    }
  }
  const bubbles=[];
  parent.addEventListener('selectionchange',e=>bubbles.push(e.target===target));
  send(0,null,true);
  assert.equal(tasks.length,0);
  send(42,null,true);
  send(42,null,true);
  notify(other,false);
  notify(other,false);
  assert.equal(tasks.length,4);
  assert.deepEqual(seen,[]);
  tasks.shift()();
  assert.equal(tasks.length,4);
  assert.equal(first.currentTarget,null);
  assert.equal(first.composedPath().length,0);
  while(tasks.length)tasks.shift()();
  assert.deepEqual(seen,[['a','selectionchange'],['a','select'],['a','select'],
    ['b','selectionchange'],['a','selectionchange']].map(row=>[...row,true,false,true,false]));
  assert.deepEqual(bubbles,[true,false,true]);
  assert.equal(target.dispatchEvent(first),true);
  assert.equal(seen.at(-1)[2],false);
  assert.deepEqual(tasks,[]);
});

test('입력과 커서 통지는 같은 변경을 합치고 실행 전에 제거된 리스너와 취소 신호를 존중한다',()=>{
  const {context,send,target,parent,tasks}=setup({moved:true});
  const events=[];
  const old=()=>events.push('old');
  const guard=new context.AbortController();
  target.addEventListener('selectionchange',old);
  target.addEventListener('selectionchange',()=>events.push('guard'),{signal:guard.signal});
  parent.addEventListener('selectionchange',()=>events.push('bubble'));
  send(42,()=>events.push('input'),'한');
  send(42,null,false);
  assert.deepEqual(events,['input']);
  target.removeEventListener('selectionchange',old);
  guard.abort();
  target.addEventListener('selectionchange',e=>{
    events.push('stop');
    e.stopPropagation();
  },{once:true});
  assert.equal(tasks.length,1);
  tasks.shift()();
  assert.deepEqual(events,['input','stop']);
  send(42,null,false);
  tasks.shift()();
  assert.deepEqual(events,['input','stop','bubble']);
});

test('선택 알림 등록 실패가 대기 표시를 남기지 않아 다음 변경을 받는다',()=>{
  const messages=[];
  let blocked=true;
  const {send,target,tasks}=setup({report:e=>messages.push(e.message),busy:()=>blocked});
  const events=[];
  target.addEventListener('selectionchange',e=>events.push(e.type));
  send(42,null,false);
  assert.deepEqual(messages,['full']);
  assert.equal(tasks.length,0);
  blocked=false;
  send(42,null,false);
  assert.equal(tasks.length,1);
  tasks.shift()();
  assert.deepEqual(events,['selectionchange']);
});
