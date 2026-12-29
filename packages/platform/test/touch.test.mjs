import test from 'node:test';
import assert from 'node:assert/strict';
import {guardButtonTaps} from '../src/touch.mjs';

function fixture(t) {
  const listeners=new Map();
  const root={contains:item=>item.inside};
  const view={
    document:{getElementById:id=>id==='app'?root:null},
    PointerEvent:class {},
    addEventListener(name,listener,capture){
      assert.equal(capture,true);
      assert.ok(!listeners.has(name));
      listeners.set(name,listener);
    },
    removeEventListener(name,listener,capture){
      assert.equal(capture,true);
      assert.equal(listeners.get(name),listener);
      listeners.delete(name);
    },
  };
  const original=Object.getOwnPropertyDescriptor(globalThis,'window');
  globalThis.window=view;
  t.after(()=>{
    if(original)Object.defineProperty(globalThis,'window',original);
    else delete globalThis.window;
  });
  const item=inside=>({inside,closest(name){assert.equal(name,'button');return this;}});
  const a=item(true),b=item(true),outside=item(false);
  function send(type,target=a,options={}){
    let canceled=false,stopped=false;
    listeners.get(type)?.({isTrusted:true,target,pointerId:7,pointerType:'touch',isPrimary:type!=='click',
      preventDefault(){canceled=true;},stopImmediatePropagation(){stopped=true;},...options});
    assert.equal(canceled,stopped);
    return stopped;
  }
  return {listeners,view,send,a,b,outside};
}

test('모바일과 문서가 없는 실행에서는 아무것도 등록하지 않는다',()=>{
  const stop=guardButtonTaps();
  stop();
  stop();
});

test('같은 버튼의 자손은 허용하고 교체된 버튼과 두 번째 접촉은 거부한다',t=>{
  const {listeners,send,a,b}=fixture(t);
  const stop=guardButtonTaps(),again=guardButtonTaps();
  t.after(()=>{stop();again();});
  assert.equal(listeners.size,5);
  stop();
  stop();
  send('pointerdown',{inside:true,closest:()=>a});
  send('blur',a);
  assert.equal(send('click',a),false);
  send('pointerdown',a);
  send('blur',a);
  a.inside=false;
  assert.equal(send('click',b),true);
  assert.equal(send('click',b),true);
  send('pointerdown',b);
  send('pointerdown',b,{pointerId:8,isPrimary:false});
  assert.equal(send('click',b),true);
  again();
  assert.equal(listeners.size,0);
});

test('다른 입력·다른 루트는 보존하고 창 이탈·후속 시작은 이전 대상을 지운다',t=>{
  const {view,send,a,b,outside}=fixture(t);
  const stop=guardButtonTaps();
  t.after(stop);
  send('pointerdown',outside);
  assert.equal(send('click',b),false);
  send('pointerdown',a);
  assert.equal(send('click',outside),false);
  for(const options of [{pointerId:0,pointerType:''},{pointerType:'mouse'},{pointerType:'pen'},
    {pointerId:8},{isTrusted:false}]){
    send('pointerdown',a);
    assert.equal(send('click',b,options),false);
    assert.equal(send('click',b),true);
  }
  for(const type of ['blur','pagehide']){
    send('pointerdown',a);
    send(type,view);
    assert.equal(send('click',b),false);
  }
  send('pointerdown',a);
  send('pointerdown',b);
  assert.equal(send('click',b),false);
  send('pointerdown',a);
  stop();
  const next=guardButtonTaps();
  t.after(next);
  assert.equal(send('click',b),false);
});

test('취소한 접촉은 버튼과 대상이 바뀌어도 다시 실행할 수 없다',t=>{
  const {view,send,a,b,outside}=fixture(t);
  t.after(guardButtonTaps());
  send('pointerdown',a);
  send('pointercancel',view);
  send('pointercancel',a);
  for(const target of [a,b,a])assert.equal(send('click',target),true);
  assert.equal(send('click',outside),false);
  assert.equal(send('click',a,{pointerId:8}),false);
  send('pointerdown',b);
  assert.equal(send('click',b),false);
});

test('같은 번호의 클릭은 한 번만 도달하고 새 주 접촉부터 다시 쓸 수 있다',t=>{
  const {send,a,b}=fixture(t);
  t.after(guardButtonTaps());
  for(const id of [0,7,7,9]){
    send('pointerdown',a,{pointerId:id});
    assert.equal(send('click',a,{pointerId:id}),false);
    for(const item of [a,b,a])assert.equal(send('click',item,{pointerId:id}),true);
  }
});

test('다중 접촉은 부 포인터가 먼저 끝나거나 취소돼도 양쪽 모두 거부한다',t=>{
  const {send,a,b}=fixture(t);
  t.after(guardButtonTaps());
  for(const order of [[8,7,9],[7,9,8],[9,8,7]]){
    send('pointerdown',a);
    for(const pointerId of [8,9])send('pointerdown',b,{pointerId,isPrimary:false});
    send('pointercancel',b,{pointerId:order[0]});
    for(const pointerId of order)assert.equal(send('click',b,{pointerId}),true);
    assert.equal(send('click',b,{pointerId:20}),false);
    send('pointerdown',b,{pointerId:8});
    assert.equal(send('click',b,{pointerId:8}),false);
  }
});

test('취소 뒤에도 다른 입력과 클릭 대상이 아닌 요소를 막지 않으며 마지막 해제 때 기록이 사라진다',t=>{
  const {send,a}=fixture(t);
  const done=guardButtonTaps();
  t.after(done);
  send('pointerdown',a);
  send('pointercancel',a);
  for(const options of [{isTrusted:false},{pointerType:'mouse'},{pointerType:'pen'},{pointerType:''}]){
    send('pointerdown',a,options);
    assert.equal(send('click',a,options),false);
  }
  assert.equal(send('click',{inside:true,closest:()=>null}),false);
  assert.equal(send('click',a),true);
  done();
  t.after(guardButtonTaps());
  assert.equal(send('click',a),false);
});

test('취소와 보조 입력은 실제 주 접촉의 식별자와 출처가 맞아야 대상을 소비한다',t=>{
  const {send,a,b}=fixture(t);
  t.after(guardButtonTaps());
  send('pointerdown',a);
  for(const options of [{isTrusted:false},{pointerType:'mouse'},{pointerId:8}])send('pointercancel',a,options);
  assert.equal(send('click',a),false);
  assert.equal(send('click',b),true);
  send('pointerdown',a);
  assert.equal(send('click',a),false);
});
