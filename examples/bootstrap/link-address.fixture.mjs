export function observeLinkAddresses() {
  const doc = document.implementation?.createHTMLDocument("") ?? document;
  if (doc !== document && doc.baseURI !== "about:blank") throw Error("빈 문서의 기준 주소");
  const link = () => doc.createElement("a");
  const image = () => doc.createElement("img");
  const keys = ["href","origin","protocol","username","password","host","hostname","port","pathname","search","hash"];
  const base = " HTTPS://first:pw@EXAMPLE.org:443/a/../b?lang=ko#link ";
  const addresses = [], changes = [], descriptors = [], errors = [];
  function result(action) {
    try { action(); return "ok"; } catch (e) { return e.name; }
  }
  function inspect(a) {
    return [a.getAttribute("href"),String(a),...keys.map(key => a[key])];
  }
  for (const [name,node,wrong,fields] of [["a",link(),image(),keys],["img",image(),link(),["src"]]]) {
    const proto = Object.getPrototypeOf(node);
    for (const key of fields) {
      const d = Object.getOwnPropertyDescriptor(proto,key);
      if (!d?.get || (key !== "origin" && !d.set)) throw Error(name+"."+key);
      descriptors.push([name,key,d.enumerable,d.configurable,d.get.length,d.set?.length ?? null,
        result(()=>d.get.call(wrong)),d.set ? result(()=>d.set.call(wrong,base)) : null,
        d.set ? result(()=>d.set.call(node)) : null,node.getAttribute(name === "a" ? "href" : "src")]);
    }
  }
  const stringify = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(link()),"toString");
  descriptors.push(["a","toString",stringify.enumerable,stringify.configurable,stringify.writable,
    stringify.value.length,result(()=>stringify.value.call(image()))]);
  for (const raw of [null,""," ","\t /posts/한 글  ","../a","?q=1","#한 글","//example.org/a",base,
                     "https://한글.example/서울?x=한 글#숲","http://[::1]:8080/a","https://[bad",
                     "data:,hi","mailto:user@example.org","https://example.org:65536/a","https://a.test/?#"]) {
    const a = link(), img = image();
    if (raw !== null) {
      a.setAttribute("href",raw);
      img.setAttribute("src",raw);
    }
    addresses.push(["attr",raw,...inspect(a),img.getAttribute("src"),img.src]);
  }
  for (const raw of [undefined,null,0,false,"#hash","../a",base,"https://a.test/\ud800","  /images/a.png\t"]) {
    const a = link(), img = image();
    a.href = raw;
    img.src = raw;
    addresses.push(["set",JSON.stringify(String(raw)),...inspect(a),img.getAttribute("src"),img.src]);
    const copy = a.cloneNode(false), icon = img.cloneNode(false);
    a.removeAttribute("href");
    img.removeAttribute("src");
    addresses.push(["clone",JSON.stringify(String(raw)),...inspect(copy),icon.getAttribute("src"),icon.src,
      a.href,a.protocol,img.src]);
  }
  const edits = [
    ["protocol","http"],["username","A B"],["password","x@y"],["host","other.example:8080"],
    ["hostname","test.example"],["port","80"],["port","70000"],["pathname","/a b/서울"],
    ["search","?a=1&b=한 글"],["hash","#목록 위"],["search",""],["hash",""],
  ];
  for (const start of [base,null,"/unresolved","mailto:x@example.org","https://[bad","#here"]) {
    const a = link();
    if (start !== null) a.href = start;
    for (const [key,value] of edits) {
      changes.push([start,key,value,result(()=>{a[key] = value;}),...inspect(a)]);
    }
  }
  for (const start of ["mailto:x@example.org","  HTTPS://EXAMPLE.ORG  ","#part","https://example.org:80/x"]) {
    for (const [key,value] of [...edits,["protocol","bad value"],["protocol","custom:"],["protocol","https:test"]]) {
      const a = link();
      a.href = start;
      changes.push([start,key,value,result(()=>{a[key] = value;}),...inspect(a)]);
    }
  }
  for (const key of [...keys.filter(key=>key!=="origin"),"src"]) {
    const el = key === "src" ? image() : link();
    const attr = key === "src" ? "src" : "href";
    el.setAttribute(attr,base);
    const symbol = result(()=>{el[key] = Symbol();});
    const thrown = result(()=>{el[key] = {toString(){ throw new RangeError(); }};});
    const before = el.getAttribute(attr);
    const changed = result(()=>{el[key] = {toString(){ el.setAttribute(attr,"https://new.org/"); return "42"; }};});
    errors.push([key,symbol,thrown,before,changed,el.getAttribute(attr),el[key]]);
  }
  const a = link(), img = image();
  const original = globalThis.URL;
  const trap = () => { throw Error("공개 API를 호출했습니다"); };
  let shadow;
  try {
    globalThis.URL = trap;
    a.setAttribute = img.setAttribute = a.getAttribute = img.getAttribute = trap;
    a.href = img.src = base;
    a.pathname = "new";
    Object.defineProperty(a,"href",{get:trap});
    shadow = [String(a),a.origin,a.pathname,img.src];
  } finally {
    globalThis.URL = original;
  }
  return {userAgent:globalThis.navigator?.userAgent,compat:document.compatMode,descriptors,addresses,changes,errors,shadow};
}
