R"SPINONJS(
  function layoutFor(element, index = 0) {
    const result = read(query.layout, nodeId(element), index);
    if (!result.exists) {
      if (result.value) fail("InvalidStateError", "현재 문서의 제출 장면이 준비되지 않았습니다");
      return { rect: [0, 0, 0, 0] };
    }
    const data = JSON.parse(result.text);
    if (!data) fail("NotSupportedError", "이 요소의 배치 형식은 조회할 수 없습니다");
    return data;
  }

  const coordinates = new WeakMap();
  function dimensions(rect) {
    const values = coordinates.get(rect);
    if (!values) throw new TypeError("DOMRectReadOnly 객체가 필요합니다");
    return values;
  }
  class DOMRectReadOnly {
    constructor(x = 0, y = 0, width = 0, height = 0) {
      coordinates.set(this, [+x, +y, +width, +height]);
    }
    get left() { const [x,,w] = dimensions(this); return Math.min(x, x + w); }
    get top() { const [,y,,h] = dimensions(this); return Math.min(y, y + h); }
    get right() { const [x,,w] = dimensions(this); return Math.max(x, x + w); }
    get bottom() { const [,y,,h] = dimensions(this); return Math.max(y, y + h); }
    toJSON() {
      const [x, y, width, height] = dimensions(this);
      return {x, y, width, height, top: this.top, right: this.right, bottom: this.bottom, left: this.left};
    }
  }
  class DOMRect extends DOMRectReadOnly {
    constructor(...args) { super(...args); mutableRects.add(this); }
  }
  const mutableRects = new WeakSet();
  for (const [index, property] of ["x", "y", "width", "height"].entries()) {
    const getter = { configurable: true, enumerable: true, get() { return dimensions(this)[index]; } };
    Object.defineProperty(DOMRectReadOnly.prototype, property, getter);
    Object.defineProperty(DOMRect.prototype, property, {
      ...getter,
      set(value) {
        if (!mutableRects.has(this)) throw new TypeError("DOMRect 객체가 필요합니다");
        dimensions(this)[index] = +value;
      },
    });
  }
  Object.assign(Element.prototype, {
    getBoundingClientRect() {
      requireNodeType(this, 1, "Element");
      const {rect} = layoutFor(this);
      if (!rect) fail("NotSupportedError", "변환했거나 단일 상자가 아닌 요소입니다");
      return new DOMRect(...rect);
    },
  });

  const styleOwner = new WeakMap();
  const propertyNames = new Map([
    ["display", "display"], ["position", "position"], ["boxSizing", "box-sizing"],
    ["width", "width"], ["height", "height"], ["fontFamily", "font-family"], ["fontSize", "font-size"], ["color", "color"],
    ["backgroundColor","background-color"], ["opacity","opacity"], ["visibility","visibility"],
    ["overflow","overflow"], ["overflowX","overflow-x"], ["overflowY","overflow-y"],
  ]);
  const borderStyles = ["top","right","bottom","left"].map(side => "border-" + side + "-style");
  for (const name of [
    "z-index", "cursor", "pointer-events", "isolation", "direction", "writing-mode",
    "text-align", "text-transform", "text-overflow", "word-break", "line-break", "overflow-wrap",
    "white-space-collapse", "text-wrap-mode", "text-decoration-style", "font-style", "font-weight",
    "flex-direction", "flex-wrap", "object-fit", ...borderStyles, "border-style",
  ]) {
    propertyNames.set(name.replace(/-([a-z])/g, (_, c) => c.toUpperCase()), name);
  }
  const boxEdges = new Map();
  for (const group of ["margin", "padding", "border"]) {
    const border = group === "border";
    const key = border ? "border-width" : group;
    propertyNames.set(border ? "borderWidth" : group, key);
    boxEdges.set(key, [key, -1]);
    ["Top","Right","Bottom","Left"].forEach((side, i) => {
      const name = group + "-" + asciiLower(side) + (border ? "-width" : "");
      propertyNames.set(group + side + (border ? "Width" : ""), name);
      boxEdges.set(name, [key, i]);
    });
  }
  const knownProperties = new Set(propertyNames.values());
  // 기준 브라우저의 번호 목록에는 축약형이 없다. 지원하는 개별 속성만 정렬한다.
  const computedNames = [...knownProperties].filter(name =>
    name !== "overflow" && name !== "border-style" && boxEdges.get(name)?.[1] !== -1).sort();
  function computedNamesFor(element) {
    const data = layoutFor(element);
    return computedNames.filter(name => {
      const side = boxEdges.get(name);
      const key = side ? side[0] : name;
      return Object.hasOwn(data, key) && data[key] != null;
    });
  }
  function ownerOfStyle(style) {
    const owner = styleOwner.get(style);
    if (!owner) throw new TypeError("CSSStyleDeclaration 객체가 필요합니다");
    return owner;
  }
  // 물리 픽셀로 맞춘 테두리를 뺀 뒤 남는 f32 오차는 길이 직렬화에서 제거한다.
  function resolvedPixels(value) {
    return Number(value.toPrecision(6)) + "px";
  }
  function compactEdges(values) {
    const [t, r, b, l] = values;
    const count = l !== r ? 4 : t !== b ? 3 : t !== r ? 2 : 1;
    return values.slice(0, count).join(" ");
  }
  function computedValue(element, name) {
    if (!knownProperties.has(name)) return "";
    const data = layoutFor(element, name === "font-family" ? 1 : 0);
    // 사방과 두 축의 축약은 같은 장면을 한 번 읽은 값만 쓴다.
    if (boxEdges.has(name)) {
      const [key, index] = boxEdges.get(name);
      if (!Object.hasOwn(data, key) || data[key] == null) return "";
      const values = data[key].map(resolvedPixels);
      if (index !== -1) return values[index];
      return compactEdges(values);
    }
    if (name === "border-style") {
      if (!borderStyles.every(key => Object.hasOwn(data, key) && data[key] != null)) return "";
      return compactEdges(borderStyles.map(key => data[key]));
    }
    if (name === "overflow") {
      if (!Object.hasOwn(data, "overflow-x") || !Object.hasOwn(data, "overflow-y")) return "";
      const x = data["overflow-x"], y = data["overflow-y"];
      return x && y ? x === y ? x : x + " " + y : "";
    }
    if (!Object.hasOwn(data, name) || data[name] == null) return "";
    const value = data[name];
    if (name === "color" || name === "background-color") {
      const rgb = value.slice(0, 3).map(v => Math.round(255 * v)).join(", ");
      return value[3] === 1 ? "rgb(" + rgb + ")" : "rgba(" + rgb + ", " + Number(value[3].toFixed(3)) + ")";
    }
    return typeof value === "number" ? resolvedPixels(value) : value;
  }
  function readOnlyStyle() {
    ownerOfStyle(this);
    fail("NoModificationAllowedError", "계산 스타일은 변경할 수 없습니다");
  }
  class CSSStyleDeclaration {
    constructor() { throw new TypeError("요소·규칙의 style 또는 getComputedStyle로 읽습니다"); }
    get length() { return propertyNamesOf(this).length; }
    get parentRule() {
      const source = ownerOfStyle(this);
      return ruleData.has(source) ? source : null;
    }
    get cssText() {
      const element = ownerOfStyle(this);
      return writableDeclaration(element, this) ? declarationData(element).cssText : "";
    }
    set cssText(value) {
      writeStyle(editableStyle(this), 4, value == null ? "" : toDOMString(value));
    }
    item(index) {
      requireArguments(arguments.length, 1, "item");
      const slot = index >>> 0;
      return propertyNamesOf(this)[slot] ?? "";
    }
    getPropertyValue(name) {
      requireArguments(arguments.length, 1, "getPropertyValue");
      return styleProperty(this, toDOMString(name));
    }
    getPropertyPriority(name) {
      const element = ownerOfStyle(this);
      requireArguments(arguments.length, 1, "getPropertyPriority");
      const key = toDOMString(name);
      return writableDeclaration(element, this) && declarationData(element, 0, key).important ? "important" : "";
    }
    setProperty(name, value, priority = "") {
      requireArguments(arguments.length, 2, "setProperty");
      setInlineValue(this, toDOMString(name), value === null ? "" : toDOMString(value),
        priority === null ? "" : toDOMString(priority));
    }
    removeProperty(name) {
      requireArguments(arguments.length, 1, "removeProperty");
      return writeStyle(editableStyle(this), 3, toDOMString(name));
    }
  }
  Object.defineProperty(CSSStyleDeclaration.prototype, Symbol.toStringTag, {
    configurable: true, value: "CSSStyleDeclaration",
  });
  Object.defineProperty(CSSStyleDeclaration.prototype, Symbol.iterator, {
    configurable: true, writable: true, value: Array.prototype.values,
  });
  function defineDeclarationProperty(property, name) {
    Object.defineProperty(CSSStyleDeclaration.prototype, property, {
      configurable: true, enumerable: true,
      get() { return styleProperty(this, name); },
      set(value) { setInlineValue(this, name, value === null ? "" : toDOMString(value), ""); },
    });
  }
  for (const [key, name] of propertyNames) {
    for (const property of new Set([key, name])) defineDeclarationProperty(property, name);
  }
  function getComputedStyle(element, pseudo = null) {
    requireNodeType(element, 1, "Element");
    if (pseudo != null && toDOMString(pseudo) !== "") {
      fail("NotSupportedError", "가상 요소의 계산 스타일은 지원하지 않습니다");
    }
    return declarationFor(element);
  }
  for (const ctor of [DOMRect, DOMRectReadOnly, CSSStyleDeclaration, getComputedStyle]) {
    Object.defineProperty(globalThis, ctor.name, {configurable: true, writable: true, value: ctor});
  }
)SPINONJS"
