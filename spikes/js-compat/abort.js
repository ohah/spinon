(() => {
  const values = [], log = (...row) => values.push(row);
  const error = f => { try { f(); } catch (err) { return err.name; } return 'none'; };
  const c = new AbortController(), s = c.signal, reason = {code:7};
  log('initial',c.signal===s, s.aborted,s.reason===undefined,s.onabort===null,
      s instanceof EventTarget,s.throwIfAborted()===undefined,Object.prototype.toString.call(s));
  const listener = function(e) {
    log('event',e.type,this===s,e.target===s,e.currentTarget===s,e.eventPhase,e.bubbles,
        e.cancelable,e.composed,e.isTrusted,e instanceof Event,s.reason===reason);
    c.abort('recursive');
  };
  const removed = () => log('removed');
  s.addEventListener('abort',listener);
  s.addEventListener('abort',listener,{once:true});
  s.onabort=()=>log('old');
  s.addEventListener('abort',{handleEvent(e){log('object',e.type);}});
  s.onabort=function(){log('handler',this===s);};
  s.addEventListener('abort',removed);s.removeEventListener('abort',removed);
  s.addEventListener('abort',()=>log('capture'),true);
  c.abort(reason);c.abort('again');
  s.addEventListener('abort',()=>log('late'));
  try { s.throwIfAborted(); } catch (e) {log('after',e===reason,s.reason===reason,s.aborted);}
  for (const arg of [null,false,0,'',undefined]) {
    const a=AbortSignal.abort(arg);
    let identical=false;
    try {a.throwIfAborted();} catch(e) {identical=e===a.reason;}
    log('static',a.aborted,identical,a.reason===arg,a.reason?.name,a.reason?.code,
        a.reason instanceof DOMException);
  }
  const empty = AbortSignal.any([]);
  const first=AbortSignal.abort('first'), second=AbortSignal.abort('second');
  log('any',empty.aborted,AbortSignal.any([first,second]).reason,
      AbortSignal.any(new Set([second,first])).reason, error(()=>AbortSignal.any([first,3])));
  const a=new AbortController(),b=new AbortController(),d=new AbortController();
  const joined=AbortSignal.any([a.signal,b.signal,a.signal]),nested=AbortSignal.any([joined,d.signal]);
  a.signal.onabort=()=>{
    log('a',joined.aborted,nested.aborted,nested.reason===reason);
    b.abort('B');
  };
  b.signal.onabort=()=>log('b',joined.reason===reason);
  joined.onabort=()=>log('joined',nested.aborted);
  nested.onabort=()=>log('nested',nested.reason===reason);
  a.abort(reason);d.abort('D');
  const x=new AbortController(),guard=new AbortController();
  x.signal.addEventListener('abort',removed,{signal:guard.signal});
  guard.abort();
  x.signal.addEventListener('abort',removed,{signal:guard.signal});
  x.signal.addEventListener('abort',function(){
    log('changed');
    x.signal.removeEventListener('abort',removed);
    x.signal.addEventListener('abort',()=>log('added'));
  });
  x.signal.addEventListener('abort',removed);
  x.abort();log('default',x.signal.reason.name,x.signal.reason.code);
  const target=new EventTarget();
  let count=0;
  target.addEventListener('tick',()=>++count,{once:true});
  target.dispatchEvent(new Event('tick')); target.dispatchEvent(new Event('tick'));
  const block=new AbortController();
  block.signal.addEventListener('abort',e=>{log('stop',count);e.stopImmediatePropagation();});
  block.signal.onabort=removed;block.abort();
  log('invalid',error(()=>new AbortSignal()),error(()=>AbortSignal.any()),
      error(()=>AbortSignal.timeout(-1)),error(()=>AbortSignal.timeout(Infinity)),
      error(()=>AbortSignal.timeout(2n)),error(()=>AbortSignal.timeout()),
      error(()=>AbortSignal.prototype.throwIfAborted.call({})),
      error(()=>AbortController.prototype.abort.call({})));
  const order = [];
  const gate = new AbortController(), child = AbortSignal.any([gate.signal]);
  const dispatch = new EventTarget(), event = new Event('x',{cancelable:true});
  dispatch.addEventListener('x', e => {order.push('x');e.preventDefault();}, {signal:child});
  const ok = dispatch.dispatchEvent(event);
  gate.abort();
  dispatch.dispatchEvent(new Event('x'));
  log('guard',ok,event.defaultPrevented,event.currentTarget===null,event.eventPhase,
      event.isTrusted,order);
  const cut = new AbortController();
  cut.signal.addEventListener('abort',removed,{signal:cut.signal});
  cut.signal.onabort=removed;cut.signal.onabort=null;cut.abort();
  const indirect = new AbortController();
  let called = 0;
  const dep = AbortSignal.any([indirect.signal]);
  dep.onabort=()=>++called;
  indirect.signal.onabort=()=>dep.dispatchEvent(new Event('other'));
  indirect.abort();
  log('empty',called,error(()=>AbortSignal.any('')),
      error(()=>dispatch.addEventListener('x',()=>{},{signal:null})),
      error(()=>AbortSignal.timeout(NaN)),error(()=>AbortSignal.timeout(-0.1)));
  const timeout=AbortSignal.timeout(0), timed=AbortSignal.any([timeout]);
  log('sync',timeout.aborted);
  queueMicrotask(()=>log('micro',timeout.aborted));
  timeout.onabort=()=>log('timeout',timed.aborted,timeout.reason.name,timeout.reason.code);
  timed.onabort=()=>{
    log('timed',timed.reason===timeout.reason);
    globalThis.abortCheck=JSON.stringify(values);
  };
})();
