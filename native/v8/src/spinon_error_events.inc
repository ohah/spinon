R"SPINONJS((function(listeners, dispatch, remove, isPromise) {
  'use strict';
  const target = globalThis;
  const base = EventTarget.prototype;
  const define = Object.defineProperty;
  const apply = Reflect.apply;
  const rows = [];
  listeners.set(target, rows);
  for (const name of ['addEventListener','removeEventListener','dispatchEvent']) {
    define(target, name, {value:base[name].bind(target), writable:true, configurable:true});
  }

  function field(event, name, value) {
    define(event, name, {value, enumerable:true, configurable:true});
  }
  class ErrorEvent extends Event {
    constructor(type, init = undefined) {
      if (!arguments.length) throw new TypeError('이벤트 이름이 필요합니다');
      super(type, init);
      field(this, 'message', init?.message === undefined ? '' : String(init.message));
      field(this, 'filename', init?.filename === undefined ? '' : String(init.filename));
      field(this, 'lineno', init?.lineno >>> 0);
      field(this, 'colno', init?.colno >>> 0);
      field(this, 'error', init?.error === undefined ? null : init.error);
    }
  }
  class PromiseRejectionEvent extends Event {
    constructor(type, init) {
      super(type, init);
      const promise = init?.promise;
      if (!isPromise(promise)) throw new TypeError('Promise가 필요합니다');
      field(this, 'promise', promise);
      field(this, 'reason', init.reason);
    }
  }
  for (const ctor of [ErrorEvent, PromiseRejectionEvent]) {
    define(ctor.prototype,Symbol.toStringTag,{value:ctor.name, configurable:true});
    define(target,ctor.name,{value:ctor, writable:true, configurable:true});
  }

  for (const type of ['error','unhandledrejection','rejectionhandled']) {
    let row = null, handler = null;
    define(target, 'on'+type, {
      enumerable:true, configurable:true,
      get() { return handler; },
      set(fn) {
        handler = typeof fn === 'function' ? fn : null;
        if (!handler) {
          if (row) remove(target,row);
          row = null;
        } else if (!row) {
          row = {type, handler:true, removed:false, fn(event) {
            if (type === 'error' && event instanceof ErrorEvent) {
              const args = [event.message,event.filename,event.lineno,event.colno,event.error];
              if (apply(handler,target,args) === true) event.preventDefault();
            } else if (apply(handler,target,[event]) === false) event.preventDefault();
          }};
          rows.push(row);
        }
      },
    });
  }

  // 네이티브가 전달하는 실제 Promise에는 사용자 정의 prototype이 있을 수 있다.
  return function notify(kind, value, detail, lineno, colno, filename) {
    let event;
    if (kind === 'error') {
      event = new ErrorEvent(kind,{cancelable:true, message:detail, lineno, colno, filename});
      field(event,'error',value);
    } else {
      event = new PromiseRejectionEvent(kind,{
        cancelable:kind === 'unhandledrejection', promise:value, reason:detail
      });
    }
    return dispatch(target,event,true);
  };
}))SPINONJS"
