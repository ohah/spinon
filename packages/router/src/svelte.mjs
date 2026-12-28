import { RouterError } from './index.mjs';

// 구독자가 첫 값을 동기적으로 받는다. 기록과 라우터 종료의 소유권은 앱에 남는다.
export function routeStore(router) {
  function subscribe(run) {
    if (typeof run!=='function') throw new RouterError('SUBSCRIBER','위치를 받을 함수가 필요합니다.');
    const send=location=>run(Object.freeze({...location,canBack:router.canBack()}));
    const unsubscribe=router.subscribe(send);
    try { send(router.current()); }
    catch (error) { unsubscribe(); throw error; }
    return unsubscribe;
  }
  return Object.freeze({subscribe});
}

export function routeLink(router,to,{replace=false}={}) {
  if (typeof replace!=='boolean') throw new RouterError('ROUTES','replace는 불리언이어야 합니다.');
  return event=>{
    const target=event?.currentTarget;
    if (event && (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey ||
        event.shiftKey || (event.button!==undefined && event.button!==0) ||
        (target?.target && target.target.toLowerCase()!=='_self') || target?.hasAttribute?.('download'))) {
      return;
    }
    event?.preventDefault();
    if (replace) router.replace(to);
    else router.push(to);
  };
}
