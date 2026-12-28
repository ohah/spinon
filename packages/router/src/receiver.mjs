// 외부 라이브러리에 기록이 있을 때에는 방문 항목에 깊이만 기록한다.
const depthKey='__spinon_depth_v1';
const owners=new WeakSet();

export function dataRouter(router,resolve,connect,ensure,onError) {
  ensure(router && typeof router.navigate==='function' && typeof router.subscribe==='function' &&
    typeof onError==='function','ROUTES','데이터 라우터와 오류 처리기가 필요합니다.');
  ensure(!owners.has(router),'OWNER','이미 연결한 라우터입니다.');
  let closed=false,waiting=null,backKey;
  const open=()=>ensure(!closed,'CLOSED','종료된 라우터 연결입니다.');
  const idle=()=>router.state.initialized && router.state.navigation.state==='idle' && !backKey;
  function depth() {
    const {state}=router.state.location;
    if (state===null || state===undefined) return 0;
    ensure(Number.isSafeInteger(state[depthKey]) && state[depthKey]>=0 &&
      Object.keys(state).length===1,'OWNER','다른 방문 상태를 변경할 수 없습니다.');
    return state[depthKey];
  }
  function current() {
    open();
    const {key,pathname,search,hash}=router.state.location;
    return resolve(pathname+search+hash,key);
  }
  function canBack() {
    open();
    return idle() && depth()>0;
  }
  function move(to,replace) {
    open();
    ensure(idle(),'BUSY','이미 방문 기록을 변경 중입니다.');
    const destination=resolve(to,'').href;
    const next=depth()+(replace?0:1);
    ensure(Number.isSafeInteger(next),'ROUTES','방문 깊이가 너무 큽니다.');
    return router.navigate(destination,{replace,state:{[depthKey]:next}});
  }
  function link(to,{replace=false}={}) {
    open();
    ensure(typeof replace==='boolean','ROUTES','replace는 불리언이어야 합니다.');
    const href=resolve(to,'').href;
    return Object.freeze({href,onClick(event) {
      const target=event?.currentTarget;
      if (event && (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey ||
          event.shiftKey || (event.button!==undefined && event.button!==0) ||
          (target?.target && target.target.toLowerCase()!=='_self') || target?.hasAttribute?.('download'))) return;
      event?.preventDefault();
      if (closed || !idle()) return;
      receive(href,replace);
    }});
  }
  function back() {
    if (!canBack()) return false;
    backKey=current().key;
    try {
      Promise.resolve(router.navigate(-1)).catch(error=>{
        backKey=undefined;
        if (!closed) onError(error);
      });
    } catch (error) { backKey=undefined; throw error; }
    return true;
  }
  function receive(to,replace) {
    if (closed) return;
    if (!idle()) { waiting={to,replace};return; }
    waiting=null;
    if (current().href===to) return;
    Promise.resolve(move(to,replace)).catch(error=>{ if (!closed) onError(error); });
  }
  const unsubscribe=router.subscribe(state=>{
    if (backKey && state.location.key!==backKey) backKey=undefined;
    if (waiting && idle()) queueMicrotask(()=>{
      if (!waiting || closed || !idle()) return;
      const {to,replace}=waiting;
      waiting=null;
      try { receive(to,replace); } catch (error) { onError(error); }
    });
  });
  let disconnect;
  try {
    current();
    depth();
    disconnect=connect(receive);
    owners.add(router);
  } catch (error) { unsubscribe(); throw error; }
  return Object.freeze({
    current,canBack,back,link,push:to=>move(to,false),replace:to=>move(to,true),
    close() {
      if (closed) return;
      closed=true;
      waiting=null;
      disconnect?.();
      unsubscribe();
      owners.delete(router);
    },
  });
}
