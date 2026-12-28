// TanStack의 기본 직렬화에서는 중복 키가 JSON 배열 하나로 합쳐진다.
export const tanStackSearch=Object.freeze({
  parseSearch(search) {
    const values=Object.create(null);
    for (const [name,value] of new URLSearchParams(search)) {
      if (!Object.hasOwn(values,name)) values[name]=value;
      else if (Array.isArray(values[name])) values[name].push(value);
      else values[name]=[values[name],value];
    }
    return values;
  },
  stringifySearch(values) {
    const result=new URLSearchParams();
    for (const [name,value] of Object.entries(values)) {
      for (const item of Array.isArray(value)?value:[value]) {
        if (typeof item!=='string') throw new TypeError('문자열 검색 조건만 사용할 수 있습니다.');
        result.append(name,item);
      }
    }
    const text=result.toString();
    return text?'?'+text:'';
  },
});

export function tanStackRouter(router,resolve,connect,ensure,onError) {
  const history=router?.history;
  ensure(typeof history?.subscribe==='function' && typeof router.load==='function' &&
    typeof onError==='function' && !router.isServer,'ROUTES','클라이언트 라우터와 오류 처리기가 필요합니다.');
  ensure(!router.options.scrollRestoration,'ROUTES','자동 스크롤 복원은 사용할 수 없습니다.');
  ensure(history.subscribers.size===0,'OWNER','이미 연결한 방문 기록입니다.');
  let pending=false,closed=false,waiting=null,value=null,disconnect,serial=0;
  const listeners=new Set();
  const open=()=>ensure(!closed,'CLOSED','종료된 라우터 연결입니다.');
  function target(to,id='') {
    const route=resolve(to,id);
    const search=router.options.parseSearch(route.search);
    ensure(router.options.stringifySearch(search)===route.search,'INVALID_URL','검색 조건의 직렬화가 달라집니다.');
    return route;
  }
  function entry() {
    const {href,state}=history.location;
    ensure(typeof state?.__TSR_key==='string' && state.__TSR_key.length &&
      Number.isSafeInteger(state.__TSR_index) && state.__TSR_index>=0,
      'OWNER','TanStack의 방문 항목이 필요합니다.');
    return target(href,state.__TSR_key);
  }
  function current() { open();return value; }
  function canBack() { open();return !pending && history.canGoBack(); }
  function change(action) {
    ensure(!history._getBlockers?.().length,'ROUTES','이 연결은 이동 차단기를 지원하지 않습니다.');
    pending=true;
    try { action();return true; } catch (error) { pending=false;throw error; }
  }
  function move(to,replace) {
    open();
    ensure(!pending,'BUSY','이미 방문 기록을 변경 중입니다.');
    const next=target(to);
    if (entry().href===next.href) return false;
    return change(()=>replace?history.replace(next.href):history.push(next.href));
  }
  function receive(to,replace) {
    if (closed) return;
    if (pending) { waiting={to,replace};return; }
    waiting=null;
    try { move(to,replace); } catch (error) { onError(error); }
  }
  // 브라우저의 뒤로 가기가 느린 로더와 겹치면 마지막 위치만 게시한다.
  async function load() {
    const generation=++serial;
    pending=true;
    try {
      const next=entry();
      await router.load();
      if (closed || generation!==serial) return;
      const {location,matches}=router.state;
      ensure(location.href===next.href && location.state.__TSR_key===next.key &&
        entry().key===next.key,'OWNER','로더와 방문 기록의 위치가 다릅니다.');
      const failed=matches.find(match=>match.status!=='success');
      const last=matches.at(-1);
      ensure(last,'ROUTES','일치하는 경로가 없습니다.');
      value=Object.freeze({...next,canBack:history.canGoBack(),status:failed?'error':'success',
        data:failed?undefined:last.loaderData});
      if (failed) onError(failed.error ?? new Error('라우트 로더가 실패했습니다.'));
    } catch (error) {
      if (!closed && generation===serial) {close();onError(error);}
      return;
    }
    if (closed || generation!==serial) return;
    pending=false;
    for (const record of [...listeners]) {
      if (listeners.has(record)) {
        try { record.run(); } catch (error) { onError(error); }
      }
    }
    if (waiting && !pending) receive(waiting.to,waiting.replace);
  }
  const unsubscribe=history.subscribe(load);
  function close() {
    if (closed) return;
    closed=true;
    waiting=null;
    listeners.clear();
    unsubscribe();
    disconnect?.();
  }
  try {
    entry();
    disconnect=connect(receive);
  } catch (error) {close();throw error;}
  const ready=load();
  return Object.freeze({
    ready,current,canBack,close,push:to=>move(to,false),replace:to=>move(to,true),
    back() { return canBack() && change(()=>history.back()); },
    subscribe(run) {
      open();
      ensure(typeof run==='function','SUBSCRIBER','변경을 받을 함수가 필요합니다.');
      const record={run};
      listeners.add(record);
      return ()=>listeners.delete(record);
    },
    async preload(to) {
      open();
      const next=target(to);
      const matches=await router.preloadRoute({to:next.pathname,
        search:router.options.parseSearch(next.search),hash:next.hash.slice(1)});
      return !closed && !!matches?.length && matches.every(match=>match.status==='success');
    },
    link(to) {
      open();
      const {href}=target(to);
      return Object.freeze({href,onClick(event) {
        const el=event?.currentTarget;
        if (event && (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey ||
            event.shiftKey || (event.button!==undefined && event.button!==0) ||
            el?.hasAttribute?.('download') || (el?.target && el.target.toLowerCase()!=='_self'))) return;
        event?.preventDefault();
        if (!pending) receive(href,false);
      }});
    },
  });
}
