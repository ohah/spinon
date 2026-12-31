R"SPINONJS(
  // 전역 이름을 앱이 바꿔도 노드를 만들 때는 문서가 등록한 생성자를 사용한다.
  const htmlTypes = new Map([
    ["div", class HTMLDivElement extends HTMLElement {}],
    ["span", class HTMLSpanElement extends HTMLElement {}],
    ["p", class HTMLParagraphElement extends HTMLElement {}],
    ["button", class HTMLButtonElement extends HTMLElement {}],
    ["fieldset", class HTMLFieldSetElement extends HTMLElement {}],
    ["a", class HTMLAnchorElement extends HTMLElement {}],
    ["ul", class HTMLUListElement extends HTMLElement {}],
    ["li", class HTMLLIElement extends HTMLElement {}],
  ]);
  for (const type of htmlTypes.values()) {
    Object.defineProperty(type.prototype, Symbol.toStringTag, {value: type.name, configurable: true});
    Object.defineProperty(globalThis, type.name, {value: type, configurable: true, writable: true});
  }
  htmlTypes.set("input", HTMLInputElement);
  htmlTypes.set("img", HTMLImageElement);
  htmlTypes.set("style", HTMLStyleElement);
  const specializedNames = new Set(Array.from(htmlTypes.keys(), name => name.toUpperCase()));

  const anchorType = htmlTypes.get("a");
  function checkLink(element) {
    if (htmlElements.get(element) !== anchorType) throw new TypeError("HTMLAnchorElement 객체가 필요합니다");
  }
  Object.defineProperties(anchorType.prototype, Object.getOwnPropertyDescriptors({
    get relList() {
      checkLink(this);
      return tokenListFor(this, "rel");
    },
    set relList(value) {
      checkLink(this);
      Reflect.set(this.relList, "value", value);
    },
    get text() {
      checkLink(this);
      return read(query.textContent, nodeId(this)).text;
    },
    set text(value) {
      checkLink(this);
      // text는 null과 undefined도 문자열로 바꾼다.
      replaceText(this, toDOMString(value));
    },
  }));

  function elementWrapper(name, id) {
    const type = htmlTypes.get(name) ?? HTMLElement;
    return new type(constructionKey, id);
  }
)SPINONJS"
