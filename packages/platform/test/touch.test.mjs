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
  assert.equal(send('click',b),false);
  send('pointerdown',b);
  send('pointerdown',b,{pointerId:8,isPrimary:false});
  assert.equal(send('click',b),true);
  again();
  assert.equal(listeners.size,0);
});

test('다른 입력·다른 루트는 보존하고 취소·창 이탈·후속 시작은 이전 대상을 지운다',t=>{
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
  for(const type of ['pointercancel','blur','pagehide']){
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
