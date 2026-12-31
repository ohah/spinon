export function observeScriptClicks() {
  const method = Object.getOwnPropertyDescriptor(HTMLElement.prototype,"click");
  if (typeof method?.value !== "function") throw Error("HTMLElement.click 없음");
  const tags = ["div","button","span","input","img","p","a","ul","li"];
  const elements = [], events = [], recursion = [], shadow = [];
  for (const tag of tags) {
    const node = document.createElement(tag);
    let calls = 0, last;
    node.addEventListener("click",e=>{
      if (calls++ === 0) {
        events.push([tag,e.type,e.constructor.name,e instanceof Event,e instanceof MouseEvent,
          e instanceof PointerEvent,e.isTrusted,e.bubbles,e.cancelable,e.composed,e.detail,
          e.which,e.view === globalThis,e.button,e.buttons,e.clientX,e.clientY,e.screenX,e.screenY,
          e.pointerId,e.pointerType,e.isPrimary,e.width,e.height,e.pressure,e.persistentDeviceId,
          e.target === node,e.currentTarget === node,e.eventPhase,e.composedPath().length]);
      }
      last = e;
    });
    const returned = node.click(), first = calls;
    const clean = [last.target === node,last.currentTarget === null,last.eventPhase,last.composedPath().length];
    const old = last;
    node.setAttribute("disabled","false");
    node.click();
    const disabled = calls;
    node.removeAttribute("disabled");
    node.click();
    elements.push([tag,returned === undefined,first,disabled,calls,old !== last,...clean]);
  }
  const a = document.createElement("a"), b = document.createElement("button");
  a.addEventListener("click",e=>{
    recursion.push("a");
    if (recursion.length < 6) { a.click(); b.click(); }
    e.preventDefault();
    recursion.push(e.defaultPrevented);
  });
  b.addEventListener("click",()=>{
    recursion.push("b");
    if (recursion.length < 6) a.click();
  });
  a.click();
  a.click();
  const disabled = document.createElement("button");
  const saved = globalThis.PointerEvent;
  const trap = ()=>{throw Error("공개 경로");};
  disabled.matches = disabled.dispatchEvent = disabled.hasAttribute = trap;
  Object.defineProperty(disabled,"disabled",{get:trap});
  disabled.addEventListener("click",e=>shadow.push([e instanceof saved,e.isTrusted]));
  try {
    globalThis.PointerEvent = trap;
    disabled.setAttribute("disabled","");
    disabled.click();
    shadow.push("구분");
    disabled.removeAttribute("disabled");
    disabled.click();
  } finally { globalThis.PointerEvent = saved; }
  const invalid = [null,{},document,Object.create(HTMLElement.prototype)].map(receiver=>{
    try { method.value.call(receiver); return "ok"; } catch (e) { return e.name; }
  });
  const descriptor = [method.enumerable,method.configurable,method.writable,method.value.name,method.value.length];
  return {descriptor,invalid,elements,events,recursion,shadow};
}

export function observeClickTrees() {
  const make = tag=>document.createElement(tag);
  const propagation = [], groups = [], moving = [];
  for (const mode of ["cancel","capture","target","immediate","once"]) {
    const parent=make("div"), target=make("button");
    parent.appendChild(target);
    const log=[];
    let last;
    function note(label,e) {
      last=e;
      log.push([label,e.eventPhase,e.defaultPrevented,e.target===target,e.currentTarget===target,
        e.composedPath().map(node=>node.localName)]);
    }
    parent.addEventListener("click",e=>{
      note("부모 캡처",e);
      if(mode==="capture")e.stopPropagation();
    },true);
    target.addEventListener("click",e=>note("대상 캡처",e),true);
    target.addEventListener("click",e=>{
      note("대상",e);
      if(mode==="cancel")e.preventDefault();
      if(mode==="target")e.stopPropagation();
      if(mode==="immediate")e.stopImmediatePropagation();
    },{once:mode==="once"});
    target.addEventListener("click",e=>note("다음",e));
    parent.addEventListener("click",e=>note("부모 버블",e));
    target.click();
    if(mode==="once")target.click();
    propagation.push([mode,log,last.currentTarget===null,last.eventPhase,last.composedPath().length,last.defaultPrevented]);
  }

  const box=make("fieldset"), first=make("legend"), second=make("legend");
  box.setAttribute("disabled","");
  box.appendChild(make("span"));
  box.appendChild(first);
  box.appendChild(second);
  for (const [name,parent] of [["첫 제목",first],["다음 제목",second],["본문",box]]) {
    for (const tag of ["button","input","a","span"]) {
      const child=make(tag);
      parent.appendChild(child);
      let count=0;
      child.addEventListener("click",()=>count++);
      child.click();
      const disabled=count;
      box.removeAttribute("disabled");
      child.click();
      box.setAttribute("disabled","");
      groups.push([name,tag,disabled,count]);
    }
  }
  const old=make("div"), fresh=make("p"), node=make("button");
  old.appendChild(node);
  old.addEventListener("click",()=>moving.push("이전"));
  fresh.addEventListener("click",()=>moving.push("현재"));
  node.addEventListener("click",e=>{
    fresh.appendChild(node);
    moving.push(e.composedPath().map(el=>el.localName));
  },{once:true});
  node.click();
  node.click();
  return {propagation,groups,moving};
}
