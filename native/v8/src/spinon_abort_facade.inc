R"SPINONJS((function(schedule, installErrors, isPromise, installNodes, installInputs) {
  'use strict';
  const listeners = new WeakMap(), signals = new WeakMap(), controllers = new WeakMap();
  const events = new WeakMap(), token = {};
  const Exception = DOMException, report = console.error.bind(console);
  const apply = Reflect.apply, now = performance.now.bind(performance);
  const fail = () => { throw new TypeError('잘못된 인수 또는 수신자입니다'); };
  const signalOf = s => signals.get(s) || fail();
  const eventOf = e => events.get(e) || fail();
  const listOf = target => listeners.get(target) || nodes?.list(target) || fail();
  const text = value => typeof value === 'symbol' ? fail() : String(value);
  const object = x => x !== null && (typeof x === 'object' || typeof x === 'function');
  function exception(name) {
    return new Exception(name === 'AbortError' ? 'signal is aborted without reason' :
      'signal timed out', name);
  }

  function cancel(state) {
    if (state.cancelable && !state.passive) state.cancelled = true;
  }
  function initialize(state, type, bubbles, cancelable) {
    // 변환이 예외를 던지면 상태를 바꾸지 않는다. 변환 도중 중첩 전송도 가능하다.
    const name = text(type);
    if (state.path) return false;
    state.type = name;
    state.bubbles = !!bubbles;
    state.cancelable = !!cancelable;
    state.stopped = state.immediate = state.cancelled = state.trusted = false;
    return true;
  }

  // 경로와 단계는 전송하는 동안만 보관한다. 취소 상태는 다음 전송에도 남는다.
  class Event {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      const name = text(type);
      if (init != null && !object(init)) fail();
      events.set(this, {
        type:name, bubbles:!!init?.bubbles, cancelable:!!init?.cancelable,
        composed:!!init?.composed, target:null, current:null, trusted:false, phase:0, path:null,
        stopped:false, immediate:false, cancelled:false, passive:false,
        time:now()
      });
      Object.defineProperty(this, 'isTrusted', {enumerable:true, get() {return eventOf(this).trusted;}});
    }
    get type() { return eventOf(this).type; }
    get timeStamp() { return eventOf(this).time; }
    get bubbles() { return eventOf(this).bubbles; }
    get cancelable() { return eventOf(this).cancelable; }
    get composed() { return eventOf(this).composed; }
    get defaultPrevented() { return eventOf(this).cancelled; }
    get target() { return eventOf(this).target; }
    get srcElement() { return eventOf(this).target; }
    get cancelBubble() { return eventOf(this).stopped; }
    set cancelBubble(value) {
      const state = eventOf(this);
      if (value) state.stopped = true;
    }
    get returnValue() { return !eventOf(this).cancelled; }
    set returnValue(value) {
      const state = eventOf(this);
      if (!value) cancel(state);
    }
    get currentTarget() { return eventOf(this).current; }
    get eventPhase() { return eventOf(this).phase; }
    composedPath() { return eventOf(this).path?.slice() ?? []; }
    preventDefault() { cancel(eventOf(this)); }
    initEvent(type, bubbles = false, cancelable = false) {
      if (!arguments.length) fail();
      initialize(eventOf(this), type, bubbles, cancelable);
    }
    stopPropagation() { eventOf(this).stopped = true; }
    stopImmediatePropagation() { eventOf(this).stopped = eventOf(this).immediate = true; }
  }

  // UIEvent의 숫자 detail과 구분한다. 사용자 데이터는 복제하지 않고 이벤트와 함께 보관한다.
  const details = new WeakMap();
  class CustomEvent extends Event {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      details.set(this, init?.detail ?? null);
    }
    get detail() {
      if (!details.has(this)) fail();
      return details.get(this);
    }
    initCustomEvent(type, bubbles = false, cancelable = false, detail = null) {
      if (!arguments.length || !details.has(this)) fail();
      if (initialize(eventOf(this), type, bubbles, cancelable)) details.set(this, detail);
    }
  }

  // 참조가 끊긴 파생 신호의 링크와 리스너 제거 예약은 관찰 대상까지 붙들지 않는다.
  const release = new FinalizationRegistry(({owner,row,field}) => {
    const target = owner.deref();
    if (!target) return;
    signalOf(target)[field].delete(row.deref());
    retain(target);
  });
  function track(child, owner, row, field) {
    release.register(child, {owner:new WeakRef(owner), row:new WeakRef(row), field}, row);
  }
  function retain(target) {
    const state = signals.get(target);
    if (!state) { nodes?.update(target); return; }
    const keep = listOf(target).length || state.removals.size;
    for (const link of state.links) link.keep = keep ? target : null;
  }
  function remove(target, row) {
    if (row.removed) return;
    row.removed = true;
    const list = listOf(target);
    list.splice(list.indexOf(row), 1);
    if (row.guard) {
      const guard = row.guard.deref();
      release.unregister(row.action);
      if (guard) {
        signalOf(guard).removals.delete(row.action);
        retain(guard);
      }
    }
    retain(target);
  }
  // 교체는 전파 중인 목록에서도 같은 자리를 사용한다. 지운 뒤 대입하면 별도 항목이다.
  function eventHandler(target, type, value, passive) {
    const list = listOf(target);
    const row = list.find(r => r.handler === eventHandler && r.type === type);
    if (arguments.length === 2) return row?.fn ?? null;
    if (!object(value)) {
      if (row) remove(target, row);
    } else if (row) {
      row.fn = value;
    } else {
      list.push({__proto__:null, type, fn:value, handler:eventHandler, passive, removed:false});
      retain(target);
    }
  }
  function invoke(current, e, state, phase, capture) {
    if (state.stopped) return;
    state.phase = phase;
    state.current = current;
    // 각 대상과 단계에서 목록을 복사하되 도중에 제거한 항목은 건너뛴다.
    for (const row of listOf(current).slice()) {
      if (state.immediate) break;
      if (row.removed || row.type !== state.type) continue;
      if (capture !== null && !!row.capture !== capture) continue;
      if (row.once) remove(current, row);
      state.passive = row.passive;
      try {
        if (row.handler === eventHandler) {
          // 호출할 수 없는 객체는 값을 유지하지만 handleEvent 리스너로 해석하지 않는다.
          if (typeof row.fn === 'function' && apply(row.fn, current, [e]) === false) cancel(state);
        } else if (typeof row.fn === 'function') apply(row.fn, current, [e]);
        else apply(row.fn.handleEvent, row.fn, [e]);
      } catch (err) {
        report(err);
      } finally {
        state.passive = false;
      }
    }
  }
  function dispatch(target, e, trusted, onActivate, onBubble) {
    const state = eventOf(e);
    listOf(target);
    if (state.path) throw new Exception('이미 전송 중입니다', 'InvalidStateError');
    const path = nodes?.path(target);
    state.trusted = trusted;
    state.target = target;
    state.path = path || [target];
    try {
      if (path) {
        for (let i = path.length - 1; i >= 0 && !state.stopped; i--) {
          invoke(path[i], e, state, i === 0 ? 2 : 1, true);
        }
        for (let i = 0; i < path.length && !state.stopped && (!i || state.bubbles); i++) {
          invoke(path[i], e, state, i === 0 ? 2 : 3, false);
          // 기존 어댑터 예외는 호출자에게 전달한다. 기본 동작 취소와 전파 중단은 별개다.
          if (!i && onActivate && !state.immediate) onActivate();
          if (onBubble && !state.immediate) onBubble(path[i]);
        }
      } else {
        invoke(target, e, state, 2, null);
      }
    } finally {
      state.phase = 0;
      state.path = state.current = null;
      state.passive = state.immediate = state.stopped = false;
    }
    return !state.cancelled;
  }
  class EventTarget {
    constructor() { listeners.set(this, []); }
    addEventListener(type, fn, opts = undefined) {
      const list = listOf(this);
      if (arguments.length < 2) fail();
      const name = text(type);
      if (fn != null && !object(fn)) fail();
      const dict = object(opts);
      const capture = dict ? !!opts.capture : !!opts;
      const once = dict && !!opts.once, passive = dict && !!opts.passive;
      const guard = dict ? opts.signal : undefined;
      if (guard !== undefined && signalOf(guard).aborted) return;
      if (fn == null || list.some(r => !r.handler && r.type === name && r.fn === fn &&
          r.capture === capture)) return;
      const row = {type:name, fn, capture, once, passive, removed:false};
      list.push(row);
      if (guard !== undefined) {
        row.guard = new WeakRef(guard);
        row.action = {target:new WeakRef(this), row:new WeakRef(row)};
        signalOf(guard).removals.add(row.action);
        track(this, guard, row.action, 'removals');
        retain(guard);
      }
      retain(this);
    }
    removeEventListener(type, fn, opts = undefined) {
      const list = listOf(this);
      if (arguments.length < 2 || (fn != null && !object(fn))) fail();
      const name = text(type);
      const capture = object(opts) ? !!opts.capture : !!opts;
      const row = list.find(r => !r.handler && r.type === name && r.fn === fn && r.capture === capture);
      if (row) remove(this,row);
    }
    dispatchEvent(e) { return dispatch(this,e,false); }
  }

  function finish(s) {
    const state = signalOf(s);
    for (const link of state.links) {
      release.unregister(link);
      const owner = link.owner.deref();
      if (owner) signalOf(owner).dependents.delete(link);
      link.keep = null;
    }
    state.links.clear();
    for (const action of state.removals) {
      const target = action.target.deref(), row = action.row.deref();
      if (target && row) remove(target,row);
    }
    state.removals.clear();
    dispatch(s,new Event('abort'),true);
  }
  function mark(s, reason) {
    const state = signalOf(s);
    state.aborted = true;
    state.reason = reason;
  }
  function abort(s, reason) {
    const state = signalOf(s);
    if (state.aborted) return;
    if (reason === undefined) reason = exception('AbortError');
    mark(s,reason);
    // 첫 리스너가 다시 취소하더라도 모든 파생 신호에 최초 사유가 보인다.
    const queue = [s];
    for (const link of state.dependents) {
      const child = link.child.deref();
      if (child && !signalOf(child).aborted) {
        mark(child,reason);
        queue.push(child);
      }
    }
    state.dependents.clear();
    for (const item of queue) finish(item);
  }
  function timeout(s, ms) {
    const part = Math.min(ms, 2147483647);
    schedule(() => {
      if (ms > part) timeout(s, ms - part);
      else abort(s,exception('TimeoutError'));
    }, part);
  }
  class AbortSignal extends EventTarget {
    constructor(key = undefined) {
      if (key !== token) fail();
      super();
      signals.set(this, {aborted:false, reason:undefined, handler:null, derived:false,
        dependents:new Set(), links:new Set(), removals:new Set()});
    }
    static abort(reason = undefined) {
      const s = new AbortSignal(token);
      mark(s, reason === undefined ? exception('AbortError') : reason);
      return s;
    }
    static timeout(milliseconds) {
      const ms = Math.trunc(+milliseconds);
      if (!Number.isFinite(ms) || ms < 0 || ms >= 2**64) fail();
      const s = new AbortSignal(token);
      timeout(s,ms);
      return s;
    }
    static any(inputs) {
      if (!object(inputs)) fail();
      const all = [];
      for (const input of inputs) {
        signalOf(input);
        all.push(input);
      }
      const result = new AbortSignal(token), state = signalOf(result);
      state.derived = true;
      const sources = new Set();
      for (const input of all) {
        const x = signalOf(input);
        if (x.aborted) {
          mark(result, x.reason);
          return result;
        }
        if (!x.derived) sources.add(input);
        else for (const link of x.links) {
          const owner = link.owner.deref();
          if (owner) sources.add(owner);
        }
      }
      for (const owner of sources) {
        const link = {owner:new WeakRef(owner), child:new WeakRef(result), keep:null};
        state.links.add(link);
        signalOf(owner).dependents.add(link);
        track(result, owner, link, 'dependents');
      }
      return result;
    }
    get aborted() { return signalOf(this).aborted; }
    get reason() { return signalOf(this).reason; }
    throwIfAborted() {
      const state = signalOf(this);
      if (state.aborted) throw state.reason;
    }
    get onabort() { return signalOf(this).handler?.fn ?? null; }
    set onabort(fn) {
      const state = signalOf(this);
      if (typeof fn !== 'function') {
        if (state.handler) remove(this,state.handler);
        state.handler = null;
      } else if (state.handler) state.handler.fn = fn;
      else {
        state.handler = {type:'abort', fn, handler:true, removed:false};
        listOf(this).push(state.handler);
        retain(this);
      }
    }
  }
  class AbortController {
    constructor() { controllers.set(this,new AbortSignal(token)); }
    get signal() { return controllers.get(this) || fail(); }
    abort(reason = undefined) { abort(controllers.get(this) || fail(),reason); }
  }
  for (const ctor of [Event, CustomEvent, EventTarget, AbortSignal, AbortController]) {
    const proto = ctor.prototype;
    for (const key of Object.getOwnPropertyNames(proto)) {
      if (key !== 'constructor') Object.defineProperty(proto,key,{enumerable:true});
    }
    Object.defineProperty(proto,Symbol.toStringTag,{value:ctor.name, configurable:true});
    Object.defineProperty(globalThis,ctor.name,{value:ctor, writable:true, configurable:true});
  }
  for (const [value, name] of ['NONE','CAPTURING_PHASE','AT_TARGET','BUBBLING_PHASE'].entries()) {
    for (const obj of [Event, Event.prototype]) Object.defineProperty(obj, name, {value, enumerable:true});
  }
  // 대상별로 아직 전달하지 않은 selectionchange만 합친다. select는 각 요청마다 별도 작업이다.
  const pendingSelection = new WeakSet();
  function selection(target, selected) {
    try {
      if (!pendingSelection.has(target)) {
        schedule(() => {
          pendingSelection.delete(target);
          dispatch(target, new Event('selectionchange', {bubbles:true}), true);
        }, 0);
        pendingSelection.add(target);
      }
      if (selected) schedule(() => dispatch(target, new Event('select', {bubbles:true}), true), 0);
    } catch (error) {
      // 이미 반영된 선택을 실패로 되돌리지 않는다. 내부 타이머 한도에 걸린 알림은 보고한다.
      report(error);
    }
  }
  // 입력을 검사하는 메서드만 신뢰된 invalid 이벤트를 보낼 수 있다.
  const nodes = installNodes?.(EventTarget, listeners, selection, target => {
    dispatch(target, new Event('invalid', {cancelable:true}), true);
  }, scriptClick, eventHandler);
  const notify = installErrors(listeners, dispatch, remove, isPromise);
  if (!nodes) return notify;
  const {InputEvent:EditorInput, FocusEvent:EditorFocus, PointerEvent:ScriptPointer,
    TransitionEvent:StyleTransition} = installInputs(Event, eventOf, listOf, text, fail);

  // 스크립트의 요청은 DOM 리스너에만 전달한다. 플랫폼이 승인한 활성화 콜백은 연결하지 않는다.
  function scriptClick(target) {
    const click = new ScriptPointer('click', {
      __proto__:null, bubbles:true, cancelable:true, composed:true, view:globalThis, pointerId:-1
    });
    dispatch(target, click, false);
  }
  // 일반 숫자 ID 전송과 JS dispatchEvent에서는 접근할 수 없는 네이티브 전용 진입점이다.
  function activate(id, handler, value, to, selected) {
    if (typeof value === 'number') {
      if (typeof selected === 'boolean') selection(nodes.editor(id).target, selected);
      nodes.moveFocus(value, to, (key, target, relatedTarget, first, second) => {
        const init = {relatedTarget, composed:true, view:globalThis};
        const event = new EditorFocus(first, init);
        dispatch(target, event, true, () => apply(handler, globalThis, [key, undefined, undefined, event]));
        dispatch(target, new EditorFocus(second, {...init, bubbles:true}), true);
      });
      return;
    }
    if (typeof value === 'boolean') {
      const field = nodes.editor(id);
      if (field) selection(field.target, value);
      return;
    }
    if (typeof value === 'string') {
      const field = nodes.editor(id);
      if (!field) return;
      const input = new EditorInput('input', {
        bubbles:true, composed:true, isComposing:field.composing, view:globalThis
      });
      if (field.moved) selection(field.target, false);
      dispatch(field.target, input, true, () => apply(handler, globalThis, [id, value, undefined, input]));
      return;
    }
    const target = nodes.activationTarget(id);
    if (!target) return;
    const click = new Event('click', {bubbles:true, cancelable:true, composed:true});
    // 기존 앱은 두 번째와 세 번째 자리를 문자열 또는 뷰포트 값으로 사용한다.
    dispatch(target, click, true, () => apply(handler, globalThis, [id, undefined, undefined, click]));
  }
  // 게시한 화면의 스타일 계산이 정한 이벤트다. 문서에서 지운 요소는 분리된 나무 안에서만 전파한다.
  const transitionTypes = ['transitionrun','transitionstart','transitionend','transitioncancel'];
  const transitionPlaces = ['','::before','::after'];
  function transition(handler, id, kind, place, propertyName, elapsedTime) {
    const event = new StyleTransition(transitionTypes[kind], {
      bubbles:true, cancelable:true, propertyName, elapsedTime, pseudoElement:transitionPlaces[place]
    });
    // 어댑터의 처리기는 요소마다 DOM 리스너 다음에 부른다. 문서와 창에는 어댑터의 요소가 없다.
    dispatch(nodes.element(id), event, true, undefined, handler && (node => {
      const key = nodes.key(node);
      if (key) apply(handler, globalThis, [key, undefined, undefined, event]);
    }));
  }
  return [notify, activate, transition];
}))SPINONJS"
