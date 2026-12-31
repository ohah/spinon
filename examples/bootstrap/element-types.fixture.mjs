// 정적인 이름 표를 관찰 함수 안에 둬 Chrome과 제품에서 같은 입력을 사용한다.
export function observeElementTypes() {
  const table = {
    div:"HTMLDivElement", span:"HTMLSpanElement", p:"HTMLParagraphElement",
    button:"HTMLButtonElement", a:"HTMLAnchorElement", ul:"HTMLUListElement",
    li:"HTMLLIElement", input:"HTMLInputElement", img:"HTMLImageElement", style:"HTMLStyleElement",
  };
  const html = "http://www.w3.org/1999/xhtml";
  const types = Object.values(table).map(name => globalThis[name]);
  const status = fn => {
    try { fn(); return "ok"; } catch (error) { return error.name; }
  };
  const label = node => Object.prototype.toString.call(node);
  const descriptor = d => [d.enumerable,d.configurable,d.writable];
  const rows = [];
  for (const [tag,name] of Object.entries(table)) {
    const type = globalThis[name];
    if (typeof type !== "function") throw Error(name + " 생성자 누락");
    const upper = tag.toUpperCase();
    const ordinary = document.createElement(upper);
    const exact = document.createElementNS(html, tag);
    const different = document.createElementNS(html, upper);
    const parent = document.createElement("div");
    parent.appendChild(ordinary);
    const deep = parent.cloneNode(true);
    const first = deep.firstChild;
    const inspect = node => [
      node.localName, label(node), Object.getPrototypeOf(node) === type.prototype,
      node.constructor === type, node instanceof HTMLElement,
      types.map(t => Number(node instanceof t)).join(""),
    ];
    const marker = Object.getOwnPropertyDescriptor(type.prototype,Symbol.toStringTag);
    let replaced;
    try {
      globalThis[name] = function Other() {};
      replaced = document.createElement(tag) instanceof type;
    } finally { globalThis[name] = type; }
    rows.push({
      tag, name:type.name, length:type.length, direct:status(() => type()), construct:status(() => new type()),
      parent:Object.getPrototypeOf(type) === HTMLElement && Object.getPrototypeOf(type.prototype) === HTMLElement.prototype,
      global:descriptor(Object.getOwnPropertyDescriptor(globalThis,name)),
      marker:[marker.value,...descriptor(marker)], replaced,
      other:[different.localName, different instanceof type, different instanceof HTMLElement],
      references:[first === deep.firstChild, first !== ordinary, parent.firstChild === ordinary],
      nodes:[ordinary, exact, ordinary.cloneNode(false), document.importNode(ordinary,false), first].map(inspect),
    });
  }
  const text = document.createTextNode("가");
  return {userAgent:globalThis.navigator?.userAgent,compat:document.compatMode,rows,
    text:[text instanceof Text,text instanceof HTMLElement,label(text)]};
}
