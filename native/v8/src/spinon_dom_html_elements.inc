R"SPINONJS(
  // 전역 이름을 앱이 바꿔도 노드를 만들 때는 문서가 등록한 생성자를 사용한다.
  const htmlTypes = new Map([
    ["div", class HTMLDivElement extends HTMLElement {}],
    ["span", class HTMLSpanElement extends HTMLElement {}],
    ["p", class HTMLParagraphElement extends HTMLElement {}],
    ["button", class HTMLButtonElement extends HTMLElement {}],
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

  function elementWrapper(name, id) {
    const type = htmlTypes.get(name) ?? HTMLElement;
    return new type(constructionKey, id);
  }
)SPINONJS"
