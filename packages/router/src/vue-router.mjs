// Vue Router의 자체 방문 항목에 소유권·키와 깊이를 보존한다.
const marker='__spinon_vue_v1';
const owners=new WeakSet();

export function vueRouter(router,resolve,connect,ensure,onError,key) {
  const history=router?.options?.history;
  ensure(history && typeof history.listen==='function' && typeof onError==='function',
    'ROUTES','Vue Router와 오류 처리기가 필요합니다.');
  ensure(!owners.has(history),'OWNER','이미 연결한 방문 기록입니다.');
  let closed=false,pending=true,waiting,location;
  const listeners=new Set();
  const open=()=>ensure(!closed,'CLOSED','종료된 라우터 연결입니다.');
  function current() {
    open();
    ensure(location,'BUSY','첫 위치를 설정하는 중입니다.');
    return location;
  }
  function canBack() {
    open();
    return !pending && !!location?.canBack;
  }
  function visit(to,depth,id=key()) {
    const href=resolve(to,id).href;
    const {path,query,hash,matched,fullPath}=router.resolve(href);
    ensure(matched.length>0 && fullPath===href,'UNREGISTERED','등록한 Vue 경로와 일치하지 않습니다.');
    return {path,query,hash,state:{[marker]:{key:id,depth,href}}};
  }
  function checked(entry,href) {
    ensure(entry && typeof entry.key==='string' && entry.key.length &&
      Number.isSafeInteger(entry.depth) && entry.depth>=0 && entry.href===href,
      'OWNER','이 라우터가 만든 방문 항목을 확인하세요.');
    return entry;
  }
  function publish(to) {
    const item=checked(history.state[marker],to.fullPath);
    location=Object.freeze({...resolve(to.fullPath,item.key),canBack:item.depth>0});
    for (const record of [...listeners]) {
      if (listeners.has(record)) {
        try { record.run(location); } catch (error) { onError(error); }
      }
    }
  }
  function resume() {
    if (closed || !waiting || pending) return;
    const {to,replace}=waiting;
    waiting=null;
    receive(to,replace);
  }
  function done() {
    pending=false;
    if (waiting) queueMicrotask(resume);
  }
  function move(to,replace) {
    open();
    ensure(!pending,'BUSY','이미 방문 기록을 변경 중입니다.');
    const entry=checked(history.state[marker],current().href);
    const depth=entry.depth+(replace?0:1);
    ensure(Number.isSafeInteger(depth),'ROUTES','방문 깊이가 너무 큽니다.');
    const next=visit(to,depth);
    pending=true;
    try { return (replace?router.replace(next):router.push(next)).then(failure=>!failure); }
    catch (error) {done();throw error;}
  }
  function receive(to,replace) {
    if (closed) return;
    if (pending) {waiting={to,replace};return;}
    waiting=null;
    if (location?.href===to) return;
    // 비동기 가드 예외는 router.onError에서 한 번만 전달한다.
    try { move(to,replace).catch(()=>false); } catch (error) { onError(error); }
  }
  const subscriptions=[];
  function close() {
    if (closed) return;
    closed=true;
    waiting=null;
    listeners.clear();
    for (const stop of subscriptions) stop();
    owners.delete(history);
  }
  const first=history.location || '/';
  const prior=history.state[marker];
  const initial=prior===undefined ? visit(first,0) :
    visit(first,checked(prior,first).depth,prior.key);
  owners.add(history);
  let ready;
  try {
    const release=connect(receive);
    if (release) subscriptions.push(release);
    subscriptions.push(history.listen(()=>{pending=true;}));
    subscriptions.push(router.afterEach((to,from,failure)=>{
      done();
      if (!failure) {
        try { publish(to); } catch (error) { close(); onError(error); }
      }
    }));
    subscriptions.push(router.onError(error=>{done();onError(error);}));
    ready=router.replace(initial).then(failure=>{
      ensure(!failure && location,'ROUTES','첫 이동을 완료하지 못했습니다.');
      return location;
    }).catch(error=>{close();throw error;});
  } catch (error) {close();throw error;}
  return Object.freeze({
    ready,current,canBack,push:to=>move(to,false),replace:to=>move(to,true),close,
    subscribe(run) {
      open();
      ensure(typeof run==='function','SUBSCRIBER','위치를 받을 함수가 필요합니다.');
      const record={run};
      listeners.add(record);
      try { if (location) run(location); }
      catch (error) {listeners.delete(record);throw error;}
      return ()=>listeners.delete(record);
    },
    back() {
      if (!canBack()) return false;
      pending=true;
      try { router.back(); } catch (error) { done();throw error; }
      return true;
    },
    link(to) {
      open();
      const href=resolve(to,'').href;
      return Object.freeze({href,onClick(event) {
        if (event && (event.defaultPrevented || event.altKey || event.metaKey || event.ctrlKey ||
            event.shiftKey || event.button!==0 || event.currentTarget?.hasAttribute?.('download') ||
            (event.currentTarget?.target && event.currentTarget.target.toLowerCase()!=='_self'))) return;
        event?.preventDefault();
        if (!pending && !closed) receive(to,false);
      }});
    },
  });
}
