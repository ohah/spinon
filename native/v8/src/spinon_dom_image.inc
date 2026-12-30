R"SPINONJS(
  const imageElements = new WeakSet();
  function checkedImage(element) {
    if (!imageElements.has(element)) throw new TypeError("HTMLImageElement 객체가 필요합니다");
    return element;
  }

  // 분리된 요소는 정수 속성만 읽는다. 연결한 요소의 CSS 길이와 비율은 배치에서 계산한다.
  function imageDimension(element, index) {
    const result = read(query.layout, nodeId(checkedImage(element)), 2);
    if (result.exists) return JSON.parse(result.text)[index];
    if (result.value) fail("InvalidStateError", "현재 문서의 이미지 장면이 준비되지 않았습니다");
    if (index >= 2) return 0;
    const raw = exactAttributeValue(element, index === 0 ? "width" : "height");
    const match = raw && /^[\t\n\f\r ]*\+?([0-9]+)/.exec(raw);
    const pixels = match ? Number(match[1]) : 0;
    return pixels <= 0xffffffff ? pixels : 0;
  }

  function setImageDimension(element, name, value) {
    checkedImage(element);
    const pixels = value >>> 0;
    setAttributeValue(element, name, pixels <= 0x7fffffff ? pixels : 0);
  }

  class HTMLImageElement extends HTMLElement {
    constructor(key, id) {
      super(key, id);
      imageElements.add(this);
    }
    get width() { return imageDimension(this, 0); }
    set width(value) { setImageDimension(this, "width", value); }
    get height() { return imageDimension(this, 1); }
    set height(value) { setImageDimension(this, "height", value); }
    get naturalWidth() { return imageDimension(this, 2); }
    get naturalHeight() { return imageDimension(this, 3); }
    get alt() { return exactAttributeValue(checkedImage(this), "alt") ?? ""; }
    set alt(value) { setAttributeValue(checkedImage(this), "alt", value); }
  }
  for (const name of ["width", "height", "naturalWidth", "naturalHeight", "alt"]) {
    Object.defineProperty(HTMLImageElement.prototype, name, {enumerable: true});
  }
  Object.defineProperty(HTMLImageElement.prototype, Symbol.toStringTag,
    {value: "HTMLImageElement", configurable: true});
  Object.defineProperty(globalThis, "HTMLImageElement",
    {value: HTMLImageElement, configurable: true, writable: true});
)SPINONJS"
