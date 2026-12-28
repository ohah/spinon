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
  run(`let reports=0; console.error=()=>reports++;
       const emit=(${source('abort_facade')})(setTimeout,${source('error_events')},isPromise);`);
  return run;
}

test('직접 만든 거절 이벤트의 입력 검사와 취소를 확인한다',()=>{
  const run=session();
  assert.throws(()=>run('new PromiseRejectionEvent("x",{promise:Object.create(Promise.prototype)})'),{name:'TypeError'});
  assert.throws(()=>run('new ErrorEvent()'),{name:'TypeError'});
  run(`const promise=Promise.resolve(), reason={};
    const e=new PromiseRejectionEvent('unhandledrejection',{promise,reason,cancelable:true});
    onunhandledrejection=()=>false;`);
  assert.equal(run('dispatchEvent(e)'),false);
  assert.equal(run('e.promise===promise && e.reason===reason && e.defaultPrevented && !e.isTrusted'),true);
  assert.equal(run('e.currentTarget===null && e.target===globalThis'),true);
});

test('속성 처리기의 순서와 제거, 수동 취소, 리스너 예외의 격리를 확인한다',()=>{
  const run=session();
  run(`const order=[];
    addEventListener('error',e=>{ order.push(1); e.preventDefault() },{passive:true});
    onerror=()=>order.push(0);
    addEventListener('error',()=>{ order.push(3); throw 1 });
    onerror=()=>{order.push(2);return true};
    addEventListener('error',()=>order.push(4));`);
  assert.equal(run('emit("error",null,"",1,1,"")'),false);
  assert.equal(run('onerror=null; emit("error",42,"",0,0,"")'),true);
  assert.equal(run('order.join("")'),'1234134');
  assert.equal(run('reports'),2);
});

test('호스트의 거절 통지는 실제 Promise와 사유를 변환하거나 검사하지 않는다',()=>{
  const run=session();
  run(`const promise=Promise.resolve(), reason=new Proxy({}, {get(){throw Error('본문 조회')}});
    Object.setPrototypeOf(promise,null);
    let ok=false;
    onrejectionhandled=e=>{
      ok=e.promise===promise && e.reason===reason && e.isTrusted;
      return false;
    };`);
  assert.equal(run('emit("rejectionhandled",promise,reason)'),true);
  assert.equal(run('ok && !reports'),true);
});
