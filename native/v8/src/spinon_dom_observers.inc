R"SPINONJS(
  // 프레임을 제공하는 세션에만 설치한다. 등록과 재시도 외에는 제출 신호를 기다린다.
  function installObservers(signal, schedule) {
    const active = new Set();
    const pending = new Set();
    let queued = 0;
    const states = new WeakMap();
    const report = queueMicrotask;
    const apply = Reflect.apply;
    let count = 0, sequence = 0, retries = 0;
    function state(owner, resize) {
      const data = states.get(owner);
      if (data?.resize !== resize) throw new TypeError("관찰자 객체가 필요합니다");
      return data;
    }
    function create(owner, callback, resize, thresholds) {
      if (typeof callback !== "function") throw new TypeError("관찰 콜백은 함수여야 합니다");
      states.set(owner, {owner, callback, resize, thresholds, order:++sequence,
        targets:new Map(), queued:[]});
    }
    function watch(data, target, box) {
      requireNodeType(target, 1, "Element");
      const record = data.targets.get(target);
      if (record && record.box === box) return;
      if (!record && count >= 512) fail("QuotaExceededError", "관찰 대상은 합해서 512개까지입니다");
      if (!record) count++;
      // 상자가 달라진 대상은 다시 등록한 순서로 보낸다. 전체 관찰 수는 같다.
      else data.targets.delete(target);
      data.targets.set(target, {box});
      active.add(data);
      retries = 0;
      signal(true, true);
    }
    function remove(data, args) {
      if (args) {
        const target = args[0];
        requireNodeType(target, 1, "Element");
        if (data.targets.delete(target)) count--;
      } else {
        count -= data.targets.size;
        data.targets.clear();
      }
      if (!data.targets.size) active.delete(data);
      signal(active.size > 0, false);
    }

    class ResizeObserver {
      constructor(callback) { create(this, callback, true); }
      observe(target, options = {}) {
        const data = state(this, true);
        requireNodeType(target, 1, "Element");
        const value = dictionary(options)?.box;
        const box = value === undefined ? "content-box" : toDOMString(value);
        if (box !== "content-box" && box !== "border-box" && box !== "device-pixel-content-box")
          throw new TypeError("알 수 없는 상자 종류입니다");
        watch(data, target, box);
      }
      unobserve(target) { remove(state(this, true), arguments); }
      disconnect() { remove(state(this, true)); }
    }
    class ResizeObserverSize {
      constructor(key, inlineSize, blockSize) {
        if (key !== constructionKey) throw new TypeError("직접 생성할 수 없습니다");
        this.inlineSize = inlineSize;
        this.blockSize = blockSize;
        Object.freeze(this);
      }
    }
    function size(rect) {
      return Object.freeze([new ResizeObserverSize(constructionKey, rect.width, rect.height)]);
    }
    // Chrome의 단일 상자는 테두리 시작점을 기준으로 내용 길이의 두 끝을 맞춘다.
    function deviceSize(content, border, scale = 1) {
      const pixels = (origin, length) => Math.round((origin + length) * scale) - Math.round(origin * scale);
      return {width:pixels(border.x, content.width), height:pixels(border.y, content.height)};
    }
    class ResizeObserverEntry {
      constructor(key, target, content, border, device) {
        if (key !== constructionKey) throw new TypeError("직접 생성할 수 없습니다");
        this.target = target;
        this.contentRect = content;
        this.contentBoxSize = size(content);
        this.borderBoxSize = size(border);
        this.devicePixelContentBoxSize = size(device);
        Object.freeze(this);
      }
    }

    // CSS 공백과 주석을 건너뛰며 부호와 지수가 있는 px, % 토큰을 읽는다.
    function parseMargin(text) {
      const gap = /(?:[\t\n\f\r ]|\/\*[\s\S]*?(?:\*\/|$))*/y;
      const number = /([+-]?(?:\d*\.\d+|\d+)(?:[eE][+-]?\d+)?)(px(?![-\w\\\u0080-\uffff])|%)/iy;
      const values = [];
      while (gap.exec(text) && gap.lastIndex < text.length) {
        number.lastIndex = gap.lastIndex;
        const match = number.exec(text);
        if (!match || values.length === 4)
          fail("SyntaxError", "관찰 여백은 px 또는 % 한 값부터 네 값까지입니다");
        const percent = match[2] === "%";
        const value = percent ? Math.fround(+match[1]) : Math.floor(+match[1]);
        if (!Number.isFinite(value) || Math.abs(value) > 1000000)
          fail("NotSupportedError", "관찰 여백이 지원 범위를 벗어났습니다");
        values.push({value, percent});
        gap.lastIndex = number.lastIndex;
      }
      const [top = {value:0, percent:false}, right = top, bottom = top, left = right] = values;
      return [top, right, bottom, left];
    }
    function marginText(values) {
      return values.map(({value, percent}) =>
        percent ? Number(value.toPrecision(6)) + "%" : value + "px").join(" ");
    }
    function rootRect(margins, viewport, scale = 1, x = 0, y = 0) {
      if (!viewport) return new DOMRectReadOnly();
      const [width, height] = viewport;
      // Chrome의 기본 루트는 축마다 물리 픽셀로 비율을 계산하고 소수부를 버린다.
      const [top, right, bottom, left] = margins.map(({value, percent}, index) => {
        if (!percent) return value;
        const basis = Math.round((index % 2 ? width : height) * scale);
        return Math.trunc(basis * value / 100) / scale;
      });
      return new DOMRectReadOnly(x-left, y-top, Math.max(0,width + left + right),
        Math.max(0,height + top + bottom));
    }

    function dictionary(options) {
      if (options != null && typeof options !== "object" && typeof options !== "function") {
        throw new TypeError("관찰 옵션 객체가 필요합니다");
      }
      return options;
    }
    function readThresholds(input) {
      const values = [];
      function add(value) {
        if (values.length === 256) fail("QuotaExceededError", "교차 임계값은 256개까지입니다");
        const number = +value;
        if (!Number.isFinite(number)) throw new TypeError("유한한 임계값이 필요합니다");
        // 유한한 입력을 단정밀도로 반올림한 뒤 범위를 검사한다.
        values.push(Math.fround(number));
      }
      const object = input !== null && (typeof input === "object" || typeof input === "function");
      const iterator = object ? input[Symbol.iterator] : undefined;
      if (iterator == null) {
        add(input === undefined ? 0 : input);
      } else {
        if (typeof iterator !== "function") throw new TypeError("올바른 임계값 반복자가 필요합니다");
        // 접근자를 두 번 실행하지 않고 중간 실패 때는 반복자를 닫는다.
        const iterable = { [Symbol.iterator]() { return apply(iterator, input, []); } };
        for (const value of iterable) add(value);
      }
      return values;
    }
    class IntersectionObserver {
      constructor(callback, options = {}) {
        if (typeof callback !== "function") throw new TypeError("관찰 콜백은 함수여야 합니다");
        dictionary(options);
        // 옵션을 사전 순서로 한 번씩 변환한 후 여백 문법과 숫자 범위를 확인한다.
        const delay = options?.delay;
        const ms = delay === undefined ? 0 : +delay;
        if (!Number.isFinite(ms)) throw new TypeError("유한한 지연 시간이 필요합니다");
        const root = options?.root ?? null;
        if (root !== null && root !== document) requireNodeType(root, 1, "Element");
        const rootMargin = options?.rootMargin;
        const marginTextValue = rootMargin === undefined ? "" : toDOMString(rootMargin);
        const scrollMargin = options?.scrollMargin;
        const scrollTextValue = scrollMargin === undefined ? "" : toDOMString(scrollMargin);
        const values = readThresholds(options?.threshold);
        if (options?.trackVisibility || Math.trunc(ms) !== 0)
          fail("NotSupportedError", "가시성 추적과 지연은 지원하지 않습니다");
        const margins = parseMargin(marginTextValue);
        const scroll = parseMargin(scrollTextValue);
        if (values.some(v => v < 0 || v > 1)) throw new RangeError("교차 임계값은 0 이상 1 이하여야 합니다");
        if (!values.length) values.push(0);
        create(this, callback, false, Object.freeze(values.sort((a,b) => a-b)));
        const data = state(this, false);
        data.margins = margins;
        data.scroll = scroll.some(m => m.value !== 0) ? scroll : null;
        data.root = root;
      }
      get root() { return state(this, false).root; }
      get rootMargin() { return marginText(state(this, false).margins); }
      get scrollMargin() {
        const scroll = state(this, false).scroll;
        return scroll ? marginText(scroll) : "0px 0px 0px 0px";
      }
      get thresholds() { return Object.freeze(state(this, false).thresholds.slice()); }
      get delay() { state(this, false); return 0; }
      get trackVisibility() { state(this, false); return false; }
      observe(target) { watch(state(this, false), target); }
      unobserve(target) { remove(state(this, false), arguments); }
      disconnect() { remove(state(this, false)); }
      takeRecords() { return consume(state(this, false)); }
    }
    class IntersectionObserverEntry {
      constructor(key, target, time, rect, viewport, hidden, clip, bounds) {
        if (key !== constructionKey) throw new TypeError("직접 생성할 수 없습니다");
        this.target = target;
        this.time = time;
        this.boundingClientRect = rect;
        // scrollMargin은 교차 판정에만 적용하고 rootBounds에는 포함하지 않는다.
        this.rootBounds = bounds;
        // null은 해당 축을 제한하는 창이 없다는 뜻이다.
        const left = Math.max(viewport.left, clip?.[0] ?? viewport.left);
        const top = Math.max(viewport.top, clip?.[1] ?? viewport.top);
        const right = Math.min(viewport.right, clip?.[2] ?? viewport.right);
        const bottom = Math.min(viewport.bottom, clip?.[3] ?? viewport.bottom);
        const x = Math.max(left, rect.left), y = Math.max(top, rect.top);
        const w = Math.min(right, rect.right) - x;
        const h = Math.min(bottom, rect.bottom) - y;
        this.isIntersecting = !hidden && w >= 0 && h >= 0;
        this.intersectionRect = this.isIntersecting ? new DOMRectReadOnly(x,y,w,h) : new DOMRectReadOnly();
        const area = rect.width * rect.height;
        this.intersectionRatio = !this.isIntersecting ? 0 : area ? Math.fround(w*h/area) : 1;
        Object.freeze(this);
      }
    }

    // 하나라도 아직 제출 전이거나 읽는 도중 장면이 바뀌면 이전 관찰값을 그대로 둔다.
    function snapshot(list) {
      const boxes = new Map(), parents = new Map();
      let stamp, stale = false;
      function sample(element) {
        if (boxes.has(element)) return boxes.get(element);
        let value = null;
        try { value = layoutFor(element); }
        catch (error) {
          if (error.name === "InvalidStateError") stale = true;
          else if (error.name !== "NotSupportedError") throw error;
        }
        if (value?.stamp) {
          if (stamp && stamp !== value.stamp) stale = true;
          stamp = value.stamp;
        }
        boxes.set(element, value);
        return value;
      }
      function parent(element) {
        if (!parents.has(element)) parents.set(element, readParent(element));
        return parents.get(element);
      }
      const scopes = new Map();
      for (const data of list) {
        const local = data.scroll || (data.root && data.root !== document);
        const bounds = local && new Map();
        if (local) scopes.set(data, bounds);
        for (const target of data.targets.keys()) {
          sample(target);
          if (local) bounds.set(target, elementScope(data, target, sample, parent));
          if (stale) return null;
        }
      }
      return {boxes, scopes};
    }

    // 제출 장면의 합쳐진 clip에는 루트 바깥 창까지 들어 있다.
    // 지정 루트와 대상 사이의 일반 블록만 다시 겹쳐 각 관찰자의 잘림을 구한다.
    function clipBox(value) {
      const [x,y,w,h] = value.rect;
      const [t,r,b,l] = value["border-width"] ?? [0,0,0,0];
      const clips = axis => ["hidden","clip","auto","scroll"].includes(value["overflow-"+axis]);
      const horizontal = clips("x"), vertical = clips("y");
      return {horizontal,vertical, x:x+l, y:y+t, width:Math.max(0,w-l-r), height:Math.max(0,h-t-b)};
    }
    function scrollBox(box, margins, scale) {
      return rootRect(margins, [box.width,box.height], scale, box.x,box.y);
    }
    function scrollable(value) {
      return ["x","y"].some(axis => ["auto","scroll","hidden"].includes(value["overflow-"+axis]));
    }
    function elementScope(data, target, sample, parent) {
      const root = data.root ?? document;
      if (root === target) return {outside:true};
      const path = [];
      for (let node = parent(target); node !== root; node = parent(node)) {
        if (!node || node === document) return {outside:true};
        path.push(node);
      }
      const implicit = root === document;
      const value = sample(implicit ? target : root);
      if (!value || value.clipped) return null;
      if (!value.stamp || value.display === "none" || value.display === "contents") return {outside:true};
      if (!value.rect) return null;
      let viewport;
      if (implicit) {
        viewport = rootRect(data.margins, value.viewport, value.scale);
      } else {
        const padding = clipBox(value);
        const [x,y,width,height] = padding.horizontal || padding.vertical ?
          [padding.x,padding.y,padding.width,padding.height] : value.rect;
        viewport = rootRect(data.margins, [width,height], value.scale, x,y);
      }
      const intersection = data.scroll && (implicit || scrollable(value)) ?
        scrollBox(viewport, data.scroll, value.scale) : viewport;
      const clip = [null,null,null,null];
      for (const node of path) {
        const mid = sample(node);
        if (!mid || mid.clipped || mid.position === "fixed" || mid.position === "absolute") return null;
        if (!mid.stamp || mid.display === "none") return {outside:true};
        if (mid.display === "contents") continue;
        if (!mid.rect) return null;
        const padding = clipBox(mid);
        const box = data.scroll && scrollable(mid) ? scrollBox(padding, data.scroll, mid.scale) : padding;
        if (padding.horizontal) {
          clip[0] = Math.max(clip[0] ?? box.x, box.x);
          clip[2] = Math.min(clip[2] ?? Infinity, box.x + box.width);
        }
        if (padding.vertical) {
          clip[1] = Math.max(clip[1] ?? box.y, box.y);
          clip[3] = Math.min(clip[3] ?? Infinity, box.y + box.height);
        }
      }
      return {viewport, intersection, clip};
    }
    function collect(data, target, record, value, time, scope) {
      if (scope === null || (!scope?.outside && !value?.rect)) return;
      const hidden = scope?.outside || !value.stamp || value.display === "none" || value.display === "contents";
      const border = hidden ? new DOMRectReadOnly() : new DOMRectReadOnly(...value.rect);
      if (data.resize) {
        if (!hidden && !value.content) return;
        const content = hidden ? new DOMRectReadOnly() : new DOMRectReadOnly(...value.content);
        const device = deviceSize(content, border, value.scale);
        const box = record.box === "border-box" ? border :
          record.box === "device-pixel-content-box" ? device : content;
        if (record.width === box.width && record.height === box.height) return;
        record.width = box.width;
        record.height = box.height;
        return new ResizeObserverEntry(constructionKey, target, content, border, device);
      }
      if (!hidden && (value.clipped || (scope && ["fixed","absolute"].includes(value.position)))) return;
      const viewport = hidden ? new DOMRectReadOnly() :
        scope?.viewport ?? rootRect(data.margins, value.viewport, value.scale);
      const entry = new IntersectionObserverEntry(constructionKey, target, time, border,
        scope?.intersection ?? viewport, hidden, scope ? scope.clip : value.clip, viewport);
      const index = data.thresholds.findIndex(v => v > entry.intersectionRatio);
      if (record.index === index && record.crossing === entry.isIntersecting) return;
      record.index = index;
      record.crossing = entry.isIntersecting;
      return entry;
    }
    function invoke(data, entries) {
      try { apply(data.callback, data.owner, [entries, data.owner]); }
      catch (error) { report(() => { throw error; }); }
    }
    function consume(data) {
      queued -= data.queued.length;
      return data.queued.splice(0);
    }
    function deliver() {
      const observers = Array.from(pending).sort((a,b) => a.order - b.order);
      pending.clear();
      for (const data of observers) if (data.queued.length) invoke(data, consume(data));
    }
    function retry() {
      if (++retries <= 2) signal(true, true);
    }
    for (const ctor of [ResizeObserver, ResizeObserverEntry, ResizeObserverSize,
                        IntersectionObserver, IntersectionObserverEntry]) {
      Object.defineProperty(globalThis, ctor.name, {configurable:true, writable:true, value:ctor});
    }
    return function frame(time) {
      const list = Array.from(active).sort((a,b) => a.order - b.order);
      const result = snapshot(list);
      if (!result) return retry();
      const {boxes, scopes} = result;
      const batches = [], changes = [];
      let size = 0;
      for (const data of list) {
        const entries = [];
        for (const [target, record] of data.targets) {
          const next = {...record};
          const entry = collect(data, target, next, boxes.get(target), time, scopes.get(data)?.get(target));
          if (entry) {
            entries.push(data.resize ? [entry, next] : entry);
            changes.push([data, target, next]);
          }
        }
        if (!data.resize) size += entries.length;
        if (entries.length) batches.push([data, entries]);
      }
      // 내부 작업 예약이 실패해도 마지막으로 전송한 크기와 임계값은 보존한다.
      try {
        if (queued + size > 1024) fail("QuotaExceededError", "대기 중인 교차 알림이 너무 많습니다");
        if (size && !pending.size) schedule(deliver, 0);
      } catch (error) {
        retry();
        throw error;
      }
      retries = 0;
      for (const [data, target, next] of changes) data.targets.set(target, next);
      for (const [data, entries] of batches) if (!data.resize) {
        pending.add(data);
        queued += entries.length;
        data.queued.push(...entries);
      }
      // 콜백에서 바꾼 문서는 다음 제출에서 읽는다. 교차 알림은 별도 작업이다.
      for (const [data, entries] of batches) if (data.resize) {
        // 앞선 콜백에서 같은 대상을 해제하고 다시 등록했을 수도 있다.
        // 수집 시점의 등록이 그대로 남은 경우에만 이번 크기를 전달한다.
        const current = [];
        for (const [entry, record] of entries) {
          if (data.targets.get(entry.target) === record) current.push(entry);
        }
        if (current.length) invoke(data, current);
      }
    };
  }
)SPINONJS"
