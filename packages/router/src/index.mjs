import { tanStackRouter } from "./tanstack.mjs";
export { tanStackSearch } from "./tanstack.mjs";
import { vueRouter } from './vue-router.mjs';
import { dataRouter } from './receiver.mjs';
// 브라우저와 모바일에서 같은 경로 해석 규칙을 쓴다. 합성 origin으로 요청을 보내지 않는다.
const origin = 'https://spinon.invalid';
const owners = new WeakSet();
let sequence = 0;
const key = () => Date.now().toString(36)+'-'+(++sequence).toString(36)+'-'+Math.random().toString(36).slice(2);

export class RouterError extends Error {
  constructor(code,message) {
    super(message);
    this.name = 'RouterError';
    this.code = code;
  }
}
function ensure(ok,code,message) {
  if (!ok) throw new RouterError(code,message);
}

function parse(to) {
  ensure(typeof to==='string' && /^\/(?!\/)/.test(to) && !/[\\\x00-\x1f\x7f]/.test(to) &&
    !/%(?![\da-f]{2})/i.test(to),'INVALID_URL','앱 내부 절대 경로가 필요합니다.');
  const url = new URL(to,origin);
  ensure(url.origin===origin && !url.pathname.startsWith('//'),'INVALID_URL','외부 URL은 사용할 수 없습니다.');
  const {pathname,search,hash} = url;
  return {pathname,search,hash,href:pathname+search+hash};
}

function locations(paths) {
  ensure(Array.isArray(paths) && paths.length>0,'ROUTES','경로를 하나 이상 등록하세요.');
  const routes = new Set();
  for (const item of paths) {
    const {pathname} = parse(item);
    ensure(!/[?#]/.test(item) && !routes.has(pathname),'ROUTES','중복이나 검색 조건이 없는 경로를 등록하세요.');
    routes.add(pathname);
  }
  return (to,id)=>{
    const next = parse(to);
    ensure(routes.has(next.pathname),'UNREGISTERED','등록되지 않은 경로입니다.');
    return Object.freeze({...next,key:id});
  };
}

function router(initial,resolve,driver) {
  let current = initial, closed = false, pending = false, notifying = false;
  const listeners = new Set();
  const open = ()=>ensure(!closed,'CLOSED','종료된 라우터입니다.');
  const idle = ()=>{
    open();
    ensure(!pending && !driver.writing && !notifying,'BUSY','이미 방문 기록을 변경 중입니다.');
  };
  function publish(next) {
    current = next;
    pending = false;
    notifying = true;
    const errors = [];
    try {
      for (const record of [...listeners]) {
        if (!listeners.has(record)) continue;
        try { record.callback(next); } catch (error) { errors.push(error); }
      }
    } finally { notifying = false; }
    if (errors.length) throw new AggregateError(errors,'이동 후 구독 처리 실패');
  }
  function move(to,replace) {
    idle();
    const next = resolve(to,key());
    driver.write(next,replace);
    open();
    publish(next);
    return next;
  }
  function close() {
    if (closed) return;
    closed = true;
    listeners.clear();
    driver.dispose?.();
  }
  driver.connect?.(publish,close);
  return Object.freeze({
    current() { open(); return current; },
    canBack() { open(); return !pending && !driver.writing && driver.canBack(); },
    push:to=>move(to,false),
    replace:to=>move(to,true),
    back() {
      idle();
      if (!driver.canBack()) return false;
      pending = true;
      try {
        const previous = driver.back();
        // 브라우저는 popstate를 받은 뒤에만 현재 위치를 바꾼다.
        if (previous) publish(previous);
      } catch (error) { pending = false; throw error; }
      return true;
    },
    subscribe(callback) {
      open();
      ensure(typeof callback==='function','SUBSCRIBER','위치 변경을 받을 함수가 필요합니다.');
      const record = {callback};
      listeners.add(record);
      return ()=>{ listeners.delete(record); };
    },
    close,
  });
}

// 앱 세션 하나에 수신 라우터 하나만 둔다. OS 등록 자체가 링크 소유권을 증명하지 않는다.
const receiver = Symbol.for('spinon.router.receive');
function connectLinks(resolve,links,navigate) {
  ensure(links && typeof links.notFound==='string','ROUTES','미등록 링크를 표시할 경로가 필요합니다.');
  const fallback=resolve(links.notFound,key()).href;
  ensure(!Object.hasOwn(globalThis,receiver),'OWNER','이미 링크를 받는 라우터가 있습니다.');
  function receive(path,launch) {
    let to=fallback;
    try {
      ensure(typeof path==='string' && path.length<=2048 && /^[\x21-\x7e]+$/.test(path) &&
        !/%(?:0[0-9a-f]|1[0-9a-f]|7f)/i.test(path),'INVALID_URL','허용하지 않는 링크입니다.');
      const raw=path.split(/[?#]/,1)[0];
      ensure(!/%(?:2f|5c|25)/i.test(raw) &&
        !raw.replace(/%2e/ig,'.').split('/').some(part=>part==='.' || part==='..'),
        'INVALID_URL','링크 경로를 확인하세요.');
      to=resolve(path,key()).href;
    } catch (error) {
      if (!(error instanceof RouterError)) throw error;
    }
    navigate(to,launch===true);
  }
  Object.defineProperty(globalThis,receiver,{value:receive,configurable:true});
  return ()=>{
    if (globalThis[receiver]===receive) delete globalThis[receiver];
  };
}

export function createMemoryRouter({routes,initial='/',links}) {
  const resolve = locations(routes);
  const stack = [resolve(initial,key())];
  let disconnect;
  const history = router(stack[0],resolve,{
    write(next,replace) {
      if (replace) stack[stack.length-1] = next;
      else stack.push(next);
    },
    canBack:()=>stack.length>1,
    back() { stack.pop(); return stack[stack.length-1]; },
    dispose() { disconnect?.(); stack.length=0; },
  });
  if (links!==undefined) disconnect=connectLinks(resolve,links,(to,launch)=>{
    if (history.current().href!==to) (launch ? history.replace : history.push)(to);
  });
  return history;
}

const marker = '__spinon_visit_v1';
export function createBrowserRouter({routes,browser=globalThis.window}) {
  ensure(browser?.history && browser.location && typeof browser.addEventListener==='function',
    'BROWSER','브라우저 방문 기록이 필요합니다.');
  const {history} = browser;
  ensure(!owners.has(history),'OWNER','이 기록을 소유한 라우터가 이미 있습니다.');
  // 첫 replaceState 도중에도 브라우저가 앱의 이동 콜백을 동기 호출할 수 있다.
  owners.add(history);
  try {
    return browserRouter(browser,history,locations(routes));
  } catch (error) {
    owners.delete(history);
    throw error;
  }
}

function browserRouter(browser,history,resolve) {
  const here = ()=>{ const {pathname,search,hash} = browser.location; return pathname+search+hash; };
  function visit(state) {
    // 다른 클라이언트의 정보를 덮어쓰지 않는다. 브라우저가 돌려준 객체와도 분리한다.
    if (!state || typeof state!=='object' || !Object.hasOwn(state,marker) || Reflect.ownKeys(state).length!==1) return;
    const entry = state[marker];
    if (!entry || typeof entry!=='object' || Reflect.ownKeys(entry).length!==4 ||
        !['owner','key','href','depth'].every(name=>Object.hasOwn(entry,name))) return;
    const {owner,key,href,depth} = entry;
    if (typeof key==='string' && key && typeof owner==='string' && owner &&
        Number.isSafeInteger(depth) && depth>=0 && href===here()) return {owner,key,href,depth};
  }
  function stored(expected) {
    const actual = visit(history.state);
    return actual && actual.owner===expected.owner && actual.key===expected.key &&
      actual.depth===expected.depth && actual.href===expected.href;
  }
  const state = history.state;
  const prior = visit(state);
  ensure(state==null || prior,'OWNER','다른 기록 상태를 덮어쓸 수 없습니다.');
  const initial = resolve(here(),prior?.key ?? key());
  let active = prior ?? {owner:key(),depth:0,key:initial.key,href:initial.href};
  // 브라우저가 오래된 방문 항목을 버려도 복원할 수 없는 기록으로 이동하지 않는다.
  let oldest = Math.max(0,active.depth+1-history.length);
  function write(entry,replace) {
    history[replace?'replaceState':'pushState']({[marker]:{...entry}},'',entry.href);
    // navigate가 취소되면 예외 없이 원래 항목이 남을 수 있다. 같은 URL에서도 키를 대조한다.
    ensure(stored(entry),'BROWSER','요청한 방문 기록이 저장되지 않았습니다.');
    active = entry;
    oldest = Math.max(oldest,active.depth+1-history.length);
  }
  if (!prior) write(active,true);
  let pop, writing = false;
  function verify() {
    ensure(stored(active),'OWNER','방문 기록의 소유권이 바뀌었습니다.');
  }
  return router(initial,resolve,{
    get writing() { return writing; },
    connect(publish,close) {
      pop = event=>{
        // 동기 쓰기 도중 직접 발송한 이벤트는 브라우저의 앞뒤 이동이 아니다.
        if (writing) return;
        let entry,next;
        try {
          entry = visit(event.state);
          ensure(entry && entry.owner===active.owner && stored(entry),'OWNER','다른 기록으로 이동했습니다.');
          next = resolve(here(),entry.key);
        } catch (error) { close(); throw error; }
        active = entry;
        publish(next);
      };
      browser.addEventListener('popstate',pop);
    },
    write(next,replace) {
      writing = true;
      try {
        verify();
        write({...active,key:next.key,href:next.href,depth:active.depth+(replace?0:1)},replace);
      } finally { writing = false; }
    },
    canBack() { verify(); return active.depth>oldest && browser.navigation?.canGoBack!==false; },
    back() { history.back(); },
    dispose() {
      browser.removeEventListener('popstate',pop);
      owners.delete(history);
    },
  });
}

export function connectReactRouter(router,{routes,links,onError}) {
  const resolve=locations(routes);
  const connect=receive=>links===undefined ? undefined : connectLinks(resolve,links,receive);
  return dataRouter(router,resolve,connect,ensure,onError);
}

export function connectVueRouter(router,{routes,links,onError}) {
  const resolve=locations(routes);
  const connect=receive=>links===undefined ? undefined : connectLinks(resolve,links,receive);
  return vueRouter(router,resolve,connect,ensure,onError,key);
}

export function connectTanStackRouter(router,{routes,links,onError}) {
  const resolve=locations(routes);
  const connect=receive=>links===undefined ? undefined : connectLinks(resolve,links,receive);
  return tanStackRouter(router,resolve,connect,ensure,onError);
}
