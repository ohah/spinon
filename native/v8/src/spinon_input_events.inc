R"SPINONJS((function(Event, eventOf, listOf, text, fail) {
  'use strict';
  // 생성 시 사전을 한 번 읽는다. 전파 중에도 필드의 원본은 이벤트에 종속된다.
  const ui = new WeakMap(), keys = new WeakMap(), mice = new WeakMap(), pens = new WeakMap();
  const get = (map, receiver) => map.get(receiver) || fail();
  const string = x => x === undefined ? '' : text(x);
  function finite(x, fallback = 0) {
    const value = x === undefined ? fallback : +x;
    return Number.isFinite(value) ? value : fail();
  }
  function pressure(x) {
    const value = Math.fround(finite(x));
    return Number.isFinite(value) ? value : fail();
  }
  function fields(ctor, map, names) {
    for (const name of names) {
      Object.defineProperty(ctor.prototype, name, {
        enumerable:true, configurable:true, get() { return get(map, this)[name]; }
      });
    }
  }

  class UIEvent extends Event {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      const detail = init?.detail | 0;
      if (init?.sourceCapabilities != null) fail();
      const view = init?.view ?? null;
      if (view !== null && view !== globalThis) fail();
      ui.set(this, {detail, view, sourceCapabilities:null, which:0});
    }
  }
  fields(UIEvent, ui, ['detail','view','sourceCapabilities','which']);

  const focus = new WeakMap();
  class FocusEvent extends UIEvent {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      const relatedTarget = init?.relatedTarget ?? null;
      if (relatedTarget !== null) listOf(relatedTarget);
      focus.set(this, {relatedTarget});
    }
  }
  fields(FocusEvent, focus, ['relatedTarget']);

  const changes = new WeakMap();
  class TransitionEvent extends Event {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      // 사전의 항목은 이름 순서로 한 번씩 읽는다.
      const elapsedTime = finite(init?.elapsedTime), propertyName = string(init?.propertyName);
      changes.set(this, {propertyName, elapsedTime, pseudoElement:string(init?.pseudoElement)});
    }
  }
  fields(TransitionEvent, changes, ['propertyName','elapsedTime','pseudoElement']);

  const edits = new WeakMap();
  class InputEvent extends UIEvent {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      const data = init?.data;
      const state = {data:data == null ? null : text(data), dataTransfer:null};
      if (init?.dataTransfer != null) fail();
      state.inputType = string(init?.inputType);
      state.isComposing = !!init?.isComposing;
      // 한 줄 입력의 대상 범위 목록은 비어 있다. 편집 가능한 문서의 StaticRange는 지원하지 않는다.
      const ranges = init?.targetRanges;
      if (ranges !== undefined) {
        for (const _ of ranges) fail();
      }
      edits.set(this, state);
    }
    getTargetRanges() { get(edits, this); return []; }
  }
  fields(InputEvent, edits, ['data','dataTransfer','inputType','isComposing']);

  function modifiers(init) {
    return {
      altKey:!!init?.altKey, ctrlKey:!!init?.ctrlKey, metaKey:!!init?.metaKey,
      AltGraph:!!init?.modifierAltGraph, CapsLock:!!init?.modifierCapsLock,
      Fn:!!init?.modifierFn, NumLock:!!init?.modifierNumLock,
      ScrollLock:!!init?.modifierScrollLock, Symbol:!!init?.modifierSymbol,
      shiftKey:!!init?.shiftKey
    };
  }
  function modifier(state, name) {
    switch (text(name)) {
      case 'Alt': return state.altKey;
      case 'Control': return state.ctrlKey;
      case 'Meta': return state.metaKey;
      case 'Shift': return state.shiftKey;
      case 'AltGraph': return state.AltGraph;
      case 'CapsLock': return state.CapsLock;
      case 'Fn': return state.Fn;
      case 'NumLock': return state.NumLock;
      case 'ScrollLock': return state.ScrollLock;
      case 'Symbol': return state.Symbol;
      default: return false;
    }
  }
  const flags = ['altKey','ctrlKey','metaKey','shiftKey'];
  class KeyboardEvent extends UIEvent {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      const state = {
        ...modifiers(init), charCode:init?.charCode >>> 0, code:string(init?.code),
        isComposing:!!init?.isComposing, key:string(init?.key), keyCode:init?.keyCode >>> 0,
        location:init?.location >>> 0, repeat:!!init?.repeat
      };
      keys.set(this, state);
      ui.get(this).which = state.keyCode;
    }
    getModifierState(key) {
      if (!arguments.length) fail();
      return modifier(get(keys,this),key);
    }
  }
  fields(KeyboardEvent, keys, [...flags,'charCode','code','isComposing','key','keyCode','location','repeat']);
  for (const [value, key] of ['STANDARD','LEFT','RIGHT','NUMPAD'].entries()) {
    for (const obj of [KeyboardEvent, KeyboardEvent.prototype]) {
      Object.defineProperty(obj,'DOM_KEY_LOCATION_'+key,{value,enumerable:true});
    }
  }

  // 0 배치 원점의 합성 좌표만 다룬다. DOM의 스크롤과 상자 이동은 여기서 조회하지 않는다.
  const nearest = n => Math.sign(n)*Math.round(Math.abs(n));
  class MouseEvent extends UIEvent {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type, init);
      const state = {
        ...modifiers(init), button:(init?.button << 16) >> 16, buttons:init?.buttons & 65535,
        clientX:finite(init?.clientX), clientY:finite(init?.clientY),
        movementX:init?.movementX | 0, movementY:init?.movementY | 0
      };
      const region = init?.region;
      if (region != null) text(region);
      const target = init?.relatedTarget ?? null;
      if (target !== null) listOf(target);
      state.relatedTarget = target;
      state.screenX = finite(init?.screenX);
      state.screenY = finite(init?.screenY);
      ui.get(this).which = (state.button+1) >>> 0;
      mice.set(this, state);
    }
    get button() {
      const button = get(mice,this).button;
      if (pens.has(this)) return button;
      return button === -1 || ['mousemove','mouseenter','mouseleave','mouseover','mouseout'].includes(eventOf(this).type)
        ? 0 : button;
    }
    getModifierState(key) {
      if (!arguments.length) fail();
      return modifier(get(mice,this),key);
    }
  }
  fields(MouseEvent, mice, [...flags,'buttons','movementX','movementY','relatedTarget']);
  for (const axis of ['X','Y']) {
    for (const name of ['client'+axis,'screen'+axis,'page'+axis,'offset'+axis,axis.toLowerCase()]) {
      const source = name === 'screen'+axis ? name : 'client'+axis;
      const round = name === 'offset'+axis ? nearest : Math.floor;
      Object.defineProperty(MouseEvent.prototype,name,{
        enumerable:true, configurable:true, get() {
          const value = get(mice,this)[source];
          return pens.has(this) && !['click','auxclick','contextmenu'].includes(eventOf(this).type)
            ? value : round(value);
        }
      });
    }
  }

  function sequence(values) {
    if (values === undefined) return [];
    const result = [];
    for (const e of values) {
      if (!pens.has(e)) fail();
      result.push(e);
    }
    return result;
  }
  const rad = Math.PI / 180;
  function orientation(s) {
    const angled = s.altitudeAngle !== undefined || s.azimuthAngle !== undefined;
    const tilted = s.tiltX !== undefined || s.tiltY !== undefined;
    s.altitudeAngle ??= Math.PI/2;
    s.azimuthAngle ??= 0;
    s.tiltX ??= 0;
    s.tiltY ??= 0;
    // 두 표현이 모두 있으면 입력값을 그대로 쓴다.
    if (angled && !tilted) {
      const slope = Math.tan(s.altitudeAngle);
      const angle = v => Math.abs(v)<1e-15 ? 0 : nearest(Math.atan(v/slope)/rad);
      s.tiltX = angle(Math.cos(s.azimuthAngle));
      s.tiltY = angle(Math.sin(s.azimuthAngle));
    } else if (!angled && tilted) {
      if (Math.abs(s.tiltX)===90 || Math.abs(s.tiltY)===90) {
        s.altitudeAngle = 0;
        if (!s.tiltY && s.tiltX<0) s.azimuthAngle = Math.PI;
        if (!s.tiltX) s.azimuthAngle = (s.tiltY>0?1:3)*Math.PI/2;
      } else {
        const x = Math.tan(s.tiltX*rad), y = Math.tan(s.tiltY*rad);
        s.altitudeAngle = Math.atan2(1,Math.hypot(x,y));
        s.azimuthAngle = Math.atan2(y,x);
        if (s.azimuthAngle<0) s.azimuthAngle += 2*Math.PI;
      }
    }
  }
  const maybeAngle = v => v === undefined ? undefined : finite(v);
  const maybeTilt = v => v === undefined ? undefined : v | 0;
  class PointerEvent extends MouseEvent {
    constructor(type, init = undefined) {
      if (!arguments.length) fail();
      super(type,init);
      const state = {
        altitudeAngle:maybeAngle(init?.altitudeAngle), azimuthAngle:maybeAngle(init?.azimuthAngle),
        coalesced:sequence(init?.coalescedEvents), height:finite(init?.height,1),
        isPrimary:!!init?.isPrimary, persistentDeviceId:init?.persistentDeviceId | 0,
        pointerId:init?.pointerId | 0, pointerType:string(init?.pointerType),
        predicted:sequence(init?.predictedEvents), pressure:pressure(init?.pressure),
        tangentialPressure:pressure(init?.tangentialPressure), tiltX:maybeTilt(init?.tiltX),
        tiltY:maybeTilt(init?.tiltY), twist:init?.twist | 0, width:finite(init?.width,1)
      };
      orientation(state);
      pens.set(this,state);
    }
    getCoalescedEvents() { return get(pens,this).coalesced.slice(); }
    getPredictedEvents() { return get(pens,this).predicted.slice(); }
  }
  fields(PointerEvent, pens, ['pointerId','pointerType','isPrimary','persistentDeviceId',
    'height','width','pressure','tangentialPressure','tiltX','tiltY','twist','altitudeAngle','azimuthAngle']);
  for (const ctor of [UIEvent,InputEvent,FocusEvent,KeyboardEvent,MouseEvent,PointerEvent,
                      TransitionEvent]) {
    const proto = ctor.prototype;
    for (const key of Object.getOwnPropertyNames(proto)) {
      if (key !== 'constructor') Object.defineProperty(proto,key,{enumerable:true});
    }
    Object.defineProperty(proto,Symbol.toStringTag,{value:ctor.name,configurable:true});
    Object.defineProperty(globalThis,ctor.name,{value:ctor,writable:true,configurable:true});
  }
  return {InputEvent, FocusEvent, PointerEvent, TransitionEvent};
}))SPINONJS"
