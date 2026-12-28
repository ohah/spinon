let users = 0;
let dispose;

// 마지막 주 접촉만 추적한다. 분리된 버튼이 다음 입력까지 살아 있지 않도록 약한 참조를 쓴다.
function install(view, root) {
  let current;
  function button(target) {
    const item = target?.closest?.('button');
    return item && root.contains(item) ? item : null;
  }
  function clear() { current = undefined; }
  function blur(event) { if (event.target === view) clear(); }
  function begin(event) {
    if (!event.isTrusted || event.pointerType !== 'touch') return;
    if (!event.isPrimary) {
      if (current) current.multiple = true;
      return;
    }
    clear();
    if (!root.contains(event.target)) return;
    const start = button(event.target);
    current = {id: event.pointerId, start: start && new WeakRef(start), multiple: false};
  }
  function cancel(event) {
    if (event.isTrusted && event.pointerType === 'touch' && current?.id === event.pointerId) clear();
  }
  function click(event) {
    // 브라우저의 터치 click은 pointerdown과 같은 ID를 가지지만 isPrimary는 거짓일 수 있다.
    if (!current || !event.isTrusted || event.pointerType !== 'touch' || current.id !== event.pointerId) return;
    const {start, multiple} = current;
    clear();
    const end = button(event.target);
    if (!end || (!multiple && start?.deref() === end)) return;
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
