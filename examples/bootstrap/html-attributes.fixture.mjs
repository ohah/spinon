// Chrome에서는 자원을 요청하지 않는 별도 문서를 사용한다.
export function observeHtmlAttributes() {
  const doc = document.implementation?.createHTMLDocument("") ?? document;
  const create = name => doc.createElement(name);
  const fields = {
    button: ["disabled","name","value","type","formEnctype","formMethod","formNoValidate","formTarget","popoverTargetAction"],
    a: ["target","download","ping","rel","hreflang","type","referrerPolicy","coords","name","rev","shape","charset"],
    img: ["decoding","loading","crossOrigin","fetchPriority","referrerPolicy","useMap","isMap","sizes","srcset",
      "name","border","hspace","vspace","align"],
    ul: ["compact","type"], li: ["type","value"], p: ["align"], div: ["align"],
  };
  const words = {
    type: ["BuTtOn","SUBMIT","reset","button ", "reſet","menu","image","1","square"],
    formEnctype: ["Text/Plain","MULTIPART/form-data","application/x-www-form-urlencoded","text/html"],
    formMethod: ["PoSt","gEt","dialog","PATCH"], popoverTargetAction: ["tOggle","Show","HIDE","close"],
    decoding: ["Async","SYNC","auto"," sync "], loading: ["LaZy","EAGER","auto","lazy "],
    fetchPriority: ["High","LOW","auto"," high "], crossOrigin: ["Anonymous","use-CREDENTIALS","use-credentials "],
    referrerPolicy: ["Origin","no-referrer","no-referrer-when-downgrade","same-origin","strict-origin",
      "ORIGIN-WHEN-CROSS-ORIGIN","strict-origin-when-cross-origin","unsafe-url","never","origin "],
  };
  const flags = ["disabled","formNoValidate","isMap","compact"];
  const descriptors = [], cases = [], copies = [], shadow = [], buttons = [];
  function status(fn) {
    try { fn(); return "ok"; }
    catch (e) { return e.name; }
  }
  for (const [tag,keys] of Object.entries(fields)) for (const key of keys) {
    const el = create(tag), proto = Object.getPrototypeOf(el);
    const id = tag + "." + key, attr = key.toLowerCase();
    const d = Object.getOwnPropertyDescriptor(proto,key);
    if (!d?.get || !d.set) throw Error(id + " 접근자 누락");
    const {get,set} = d;
    let converted = 0;
    const arg = {valueOf(){converted++;return 7;},toString(){converted++;return "7";}};
    const wrong = create(tag === "button" ? "input" : "button");
    descriptors.push([id,get.name,set.name,get.length,set.length,d.enumerable,d.configurable,
      status(() => get.call(wrong)),status(() => set.call(wrong,arg)),converted,
      status(() => set.call(create(tag))),Object.hasOwn(el,key)]);
    function row(label,action) {
      const result = status(action);
      cases.push([id,label,result,el[key],el.getAttribute(attr)]);
    }
    row("initial",()=>{});
    row("none",()=>set.call(el));
    row("empty",()=>el.setAttribute(attr,""));
    row("raw",()=>el.setAttribute(attr,"FaLsE"));
    row("remove",()=>el.removeAttribute(attr));
    const failure = {toString(){throw new RangeError();}};
    let values = ["","  가 나  ","MiXeD",false,0,null,undefined,Symbol(),failure];
    if (flags.includes(key)) values = [true,false,"false","",3,0,{},null,undefined,Symbol(),0n,failure];
    if (id === "li.value" || key === "hspace" || key === "vspace") {
      for (const raw of ["+3"," \t-17px","3.4","1e3","-0","-1"," + 2","\u00a02","001","2147483647",
        "-2147483648","-2147483649","2147483648","4294967295","4294967296","99999999999999999999"]) {
        row("raw:" + raw,()=>el.setAttribute(attr,raw));
      }
      values = [0,3,-1,-2.7,4.6," -5 ",null,undefined,2147483647,2147483648,-2147483649,
        4294967295,4294967296,4294967298,NaN,Infinity,1n,Symbol(),failure];
    } else values.push(...(words[key] ?? []));
    values.forEach((v,i) => row("set:" + i,()=>{ el[key] = v; }));
    row("object",()=>{ el[key] = arg; });
    const copy = el.cloneNode(false);
    const original = [copy[key],copy.getAttribute(attr)];
    copy.removeAttribute(attr);
    copies.push([id,...original,copy[key],el[key],el.getAttribute(attr)]);
    el.getAttribute = el.setAttribute = el.removeAttribute = () => { throw Error("가린 메서드"); };
    const result = status(()=>{ el[key] = "17"; });
    shadow.push([id,result,el[key],Element.prototype.getAttribute.call(el,attr)]);
  }
  for (const command of ["command","commandfor","popovertarget"]) {
    const button = create("button");
    button.setAttribute(command,"");
    buttons.push([command,"present",button.type]);
    button.setAttribute(command,"x");
    for (const raw of [null,"","auto","INVALID","submit","RESET","button"]) {
      if (raw !== null) button.setAttribute("type",raw);
      buttons.push([command,raw,button.type]);
    }
  }
  const select = create("select"), before = create("option"), first = create("button");
  select.appendChild(first);
  buttons.push(["select","first",first.type]);
  select.insertBefore(before,first);
  buttons.push(["select","second",first.type]);
  return {userAgent:globalThis.navigator?.userAgent,compat:document.compatMode,descriptors,cases,copies,shadow,buttons};
}
