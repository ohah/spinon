let users = 0;
let dispose;

// 한 주 접촉에서 시작한 포인터들만 기록한다. 종료 뒤에는 번호만 남긴다.
function install(view, root) {
  let primary, start;
  const closed = new Set();
  function button(target) {
    const item = target?.closest?.('button');
    return item && root.contains(item) ? item : null;
  }
  function clear() {
    primary = start = undefined;
    closed.clear();
  }
  function closePrimary() {
    closed.add(primary);
    start = undefined;
  }
  function blur(event) { if (event.target === view) clear(); }
  function begin(event) {
    if (!event.isTrusted || event.pointerType !== 'touch') return;
    if (!event.isPrimary) {
      if (primary !== undefined) {
        closePrimary();
        closed.add(event.pointerId);
      }
      return;
    }
    clear();
    if (!root.contains(event.target)) return;
    primary = event.pointerId;
    const item = button(event.target);
    start = item && new WeakRef(item);
  }
  function cancel(event) {
    if (event.isTrusted && event.pointerType === 'touch' && primary !== undefined &&
        primary === event.pointerId) closePrimary();
  }
  function click(event) {
    // 브라우저의 터치 click은 pointerdown과 같은 ID를 가지지만 isPrimary는 거짓일 수 있다.
    if (primary === undefined || !event.isTrusted || event.pointerType !== 'touch') return;
    const duplicate = closed.has(event.pointerId);
    if (!duplicate && event.pointerId !== primary) return;
    const first = start?.deref();
    closePrimary();
    const end = button(event.target);
    if (!end || (!duplicate && first === end)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
  }
  const listeners = {pointerdown: begin, pointercancel: cancel, click, blur, pagehide: clear};
  for (const [name, listener] of Object.entries(listeners)) view.addEventListener(name, listener, true);
  return () => {
    clear();
    for (const [name, listener] of Object.entries(listeners)) view.removeEventListener(name, listener, true);
  };
}

export function guardButtonTaps() {
  const view = globalThis.window;
  if (!view?.PointerEvent || typeof WeakRef !== 'function') return () => {};
  const root = view.document.getElementById('app');
  if (!root) return () => {};
  if (!users) dispose = install(view, root);
  ++users;
  let active = true;
  return () => {
    if (!active) return;
    active = false;
    if (--users) return;
    dispose();
    dispose = undefined;
  };
}
