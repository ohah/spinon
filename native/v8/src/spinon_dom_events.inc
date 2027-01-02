R"SPINONJS(
  // 앱에는 설치 함수를 노출하지 않는다. 작업 세션에서 EventTarget을 만든 뒤 한 번만 연결한다.
  function installNodeEvents(EventTarget, listeners, onSelection, onInvalid, onClick, eventHandler) {
    "use strict";
    notifyInvalid = onInvalid;
    notifySelection = onSelection;
    Object.setPrototypeOf(Node.prototype, EventTarget.prototype);
    Object.setPrototypeOf(Node, EventTarget);

    // 처리기 프로퍼티의 범위와 이벤트를 생성하는 호스트의 범위는 별개다.
    const common = [
      "abort animationcancel animationend animationiteration animationstart auxclick",
      "beforeinput beforematch beforetoggle beforexrselect blur cancel canplay canplaythrough",
      "change click close command contentvisibilityautostatechange contextlost contextmenu",
      "contextrestored copy cuechange cut dblclick drag dragend dragenter dragleave dragover",
      "dragstart drop durationchange emptied ended error focus formdata gotpointercapture input",
      "installresult invalid keydown keypress keyup load loadeddata loadedmetadata loadstart",
      "lostpointercapture mousedown mouseenter mouseleave mousemove mouseout mouseover mouseup",
      "mousewheel paste pause play playing pointercancel pointerdown pointerenter pointerleave",
      "pointermove pointerout pointerover pointerrawupdate pointerup progress ratechange reset",
      "resize scroll scrollend scrollsnapchange scrollsnapchanging securitypolicyviolation",
      "seeked seeking select selectionchange selectstart slotchange stalled submit suspend",
      "timeupdate toggle transitioncancel transitionend transitionrun transitionstart",
      "volumechange waiting webkitanimationend webkitanimationiteration webkitanimationstart",
      "webkittransitionend wheel",
    ].join(" ").split(" ");
    const documentOnly = [
      "beforecopy beforecut beforepaste freeze fullscreenchange fullscreenerror",
      "pointerlockchange pointerlockerror prerenderingchange readystatechange resume search",
      "visibilitychange webkitfullscreenchange webkitfullscreenerror",
    ].join(" ").split(" ");
    const legacy = {
      webkitanimationstart: "webkitAnimationStart",
      webkitanimationend: "webkitAnimationEnd",
      webkitanimationiteration: "webkitAnimationIteration",
      webkittransitionend: "webkitTransitionEnd",
    };
    const windowTarget = globalThis;
    function handlers(proto, names, valid) {
      function receiver(target) {
        if (proto === windowTarget && target == null) return windowTarget;
        if (!valid(target)) throw new TypeError("이벤트 처리기의 대상이 올바르지 않습니다");
        return target;
      }
      for (const name of names) {
        const key = "on" + name;
        const type = legacy[name] ?? name;
        const passive = proto !== HTMLElement.prototype && (type === "wheel" || type === "mousewheel");
        const descriptor = Object.getOwnPropertyDescriptor({
          get [key]() { return eventHandler(receiver(this), type); },
          set [key](value) { eventHandler(receiver(this), type, value, passive); },
        }, key);
        Object.defineProperty(proto, key, descriptor);
      }
    }
    handlers(HTMLElement.prototype, common, target => htmlElements.has(target));
    handlers(Document.prototype, common.concat(documentOnly), target => target === document);
    // 전역 onerror는 ErrorEvent의 별도 호출 규칙을 사용한다.
    handlers(windowTarget, common.filter(name => !["copy","cut","paste","error"].includes(name)),
      target => target === windowTarget);

    // 같은 요소의 중첩 요청만 막는다. 활성 여부는 호출 시점의 문서에서 읽는다.
    const clicking = new WeakSet();
    Object.assign(HTMLElement.prototype, {
      click() {
        if (!htmlElements.has(this)) throw new TypeError("HTMLElement 객체가 필요합니다");
        if (clicking.has(this) || read(query.selector, nodeId(this), 2, ":disabled").exists) return;
        clicking.add(this);
        try { onClick(this); }
        finally { clicking.delete(this); }
      },
    });

    // 연결된 리스너는 문서가 소유한다. 분리된 트리는 구성원 하나라도 JS에서 도달할 때만
    // 구성원끼리 참조한다. 숫자 키와 정리 표식은 wrapper와 콜백을 잡지 않는다.
    const ids = new Map();
    let owners = new WeakMap();
    const release = new FinalizationRegistry(({id, ticket}) => {
      if (ids.get(id) === ticket) ids.delete(id);
    });
    function refresh() {
      const next = new WeakMap();
      const connected = new Set();
      next.set(document, connected);
      for (const id of ids.keys()) {
        const target = getNodeWrapper(id);
        if (!target) {
          ids.delete(id);
          continue;
        }
        if (next.has(target)) continue;
        let root = target;
        for (let parent; (parent = readParent(root));) root = parent;
        if (root === document) {
          connected.add(target);
          continue;
        }
        const group = new Set([root]);
        for (const member of group) {
          next.set(member, group);
          const count = read(query.childCount, nodeId(member)).value;
          for (let index = 0; index < count; index++) group.add(childAt(member, index));
        }
      }
      owners = next;
    }

    // 렌더러와 DOM이 같은 트리를 사용한다. 거부된 변경에서는 관계를 유지한다.
    function observe(commitBatch) {
      return function (...args) {
        const receipt = commitBatch(...args);
        if (ids.size && receipt.changed) refresh();
        return receipt;
      };
    }
    internal.commitDocumentBatch = observe(internal.commitDocumentBatch);
    const claim = internal.claimRenderer;
    internal.claimRenderer = (...args) => observe(claim(...args));

    return {
      list(target) {
        if (!nodeIds.has(target)) return null;
        const rows = [];
        listeners.set(target, rows);
        return rows;
      },
      update(target) {
        const id = nodeIds.get(target);
        if (!id) return;
        const ticket = ids.get(id);
        if (listeners.get(target).length) {
          if (ticket) return;
          const key = {};
          ids.set(id, key);
          release.register(target, {id, ticket:key}, key);
          if (owners.has(target)) return;
        } else {
          if (!ticket) return;
          release.unregister(ticket);
          ids.delete(id);
        }
        refresh();
      },
      // 입력 키는 Rust가 현재 제출 장면과 렌더러 소유권을 검증한 뒤에만 전달한다.
      editor(id) {
        if (read(query.nodeInfo, id).text !== "INPUT") return null;
        const flags = read(query.inputValue, id, 1).value;
        return {target:wrap(id), composing:!!(flags & 1), moved:!!(flags & 2)};
      },
      moveFocus(from, to, send) {
        // 두 래퍼는 전파 중에만 잡는다. 나가는 처리기가 새 입력을 없애면 진입을 취소한다.
        const old = from ? wrap(from) : null;
        const next = to ? wrap(to) : null;
        if (old) {
          leavingInput = true;
          try { send(from, old, next, 'blur', 'focusout'); }
          finally { leavingInput = false; }
        }
        if (next && activeInput() === to) send(to, next, old, 'focus', 'focusin');
      },
      element: wrap,
      key: node => nodeIds.get(node) ?? 0,
      activationTarget(id) {
        const name = read(query.nodeInfo, id).text;
        if (name !== "BUTTON" && name !== "A") return null;
        return wrap(id);
      },
      path(target) {
        if (!nodeIds.has(target)) return null;
        const path = [target];
        for (let node = target; (node = readParent(node));) path.push(node);
        if (path[path.length - 1] === document) path.push(globalThis);
        return path;
      },
    };
  }
)SPINONJS"
