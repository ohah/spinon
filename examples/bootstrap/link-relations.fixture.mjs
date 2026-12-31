export function observeLinkRelations() {
  const a = document.createElement("a");
  const tokens = a.relList;
  const classes = a.classList;
  const mutations = [], supported = [], failures = [], descriptors = [];
  const result = fn => {
    try { return ["ok",fn()]; } catch (e) { return ["error",e.name]; }
  };
  const proto = Object.getPrototypeOf(a);
  for (const name of ["relList","text"]) {
    const d = Object.getOwnPropertyDescriptor(proto,name);
    if (!d?.get || !d.set) throw Error("접근자 없음 "+name);
    let converted = 0;
    const wrong = document.createElement("span");
    descriptors.push([name,d.enumerable,d.configurable,d.get.name,d.set.name,d.get.length,d.set.length,
      result(()=>d.get.call(wrong)),result(()=>d.set.call(wrong,{toString(){ converted++; return "x"; }})),converted]);
  }
  descriptors.push([tokens instanceof DOMTokenList,tokens === a.relList,tokens !== classes,
    Object.prototype.toString.call(tokens),Object.getPrototypeOf(tokens) === Object.getPrototypeOf(classes)]);
  a.className = " 메뉴  메뉴\t링크 ";
  a.href = "/help";
  function step(label,change) {
    const status = result(change);
    mutations.push([label,status,a.rel,a.getAttribute("rel"),tokens.value,String(tokens),tokens.length,
      tokens[0],tokens.item(1),[...tokens],Object.keys(tokens),[...tokens.entries()],
      a.relList === tokens,classes.value,[...classes],a.getAttribute("href")]);
  }
  step("처음",()=>tokens.remove("없음"));
  step("인수 없는 추가",()=>tokens.add());
  step("원문",()=>{a.rel = "  nofollow\topener  nofollow\nOPENER\f한글\r두\u00a0단어 ";});
  const names = ["noopener","noreferrer","opener","nofollow","alternate","author","bookmark","canonical",
    "dns-prefetch","external","help","icon","license","manifest","me","modulepreload","next","ping",
    "preconnect","prefetch","preload","prev","search","stylesheet","tag","privacy-policy","terms-of-service",
    "expect","compression-dictionary","sponsored","ugc","OpEnEr"," noopener ","","한글","no\u00a0opener"];
  for (const name of names.flatMap(n=>[n,n.toUpperCase()])) {
    supported.push([name,tokens.supports(name),tokens.contains(name),result(()=>classes.supports(name))]);
  }
  step("여러 토큰 추가",()=>tokens.add("opener","noopener","noopener"));
  step("제거",()=>tokens.remove("opener","한글","누락"));
  step("강제 추가",()=>tokens.toggle("noopener",true));
  step("반전",()=>tokens.toggle("OPENER"));
  step("교체",()=>tokens.replace("nofollow","noopener"));
  step("없는 이름 교체",()=>tokens.replace("없음","rel"));
  step("value 대입",()=>{tokens.value = "새  값 새";});
  step("목록 대입",()=>{a.relList = "A B C";});
  const iterator = tokens.values();
  function next() {
    const {value,done} = iterator.next();
    return [value,done];
  }
  step("순회 시작",next);
  step("순회 중 원문 교체",()=>{a.setAttribute("REL","D E");return next();});
  step("클래스 추가",()=>classes.add("opener"));
  step("클래스 교체",()=>classes.replace("링크","D"));
  step("클래스 제거",()=>classes.remove("메뉴"));
  step("속성 제거",()=>a.removeAttribute("REL"));
  for (const v of [null,undefined,false,0,"","  "]) step("목록 "+String(v),()=>{a.relList=v;});
  step("인수 생략",()=>Object.getOwnPropertyDescriptor(proto,"relList").set.call(a));
  step("변환 중 변경",()=>tokens.add({toString(){a.rel = "지금";return "이후";}}));
  for (const call of [
    ()=>tokens.add("앞",""),()=>tokens.remove("지금","공 백"),()=>tokens.toggle("\t"),
    ()=>tokens.replace("공 백",""),()=>tokens.add("앞",Symbol()),()=>tokens.contains(),
    ()=>tokens.supports(),()=>tokens.supports(Symbol()),()=>tokens.supports.call({},"opener"),
    ()=>{a.relList=Symbol();},()=>{tokens.value=Symbol();},
    ()=>tokens.add("앞",{toString(){a.rel = "변환";throw new RangeError();}}),
  ]) failures.push([result(call),a.rel,tokens.value,classes.value]);
  const copy = a.cloneNode(false);
  copy.relList.add("독립");
  copy.classList.add("사본");
  const clone = [copy.relList !== tokens,copy.classList !== classes,copy.rel,copy.className,a.rel,a.className];
  const trap = () => {throw Error("공개 속성 메서드");};
  a.getAttribute = a.setAttribute = a.removeAttribute = trap;
  tokens.add("가림");
  let forwarded;
  Object.defineProperty(tokens,"value",{set(v){forwarded=v;}});
  a.relList = "목록 대입";
  const shadow = [String(tokens),a.rel,forwarded,classes.value];
  const forward = [];
  for (const key of ["relList","classList"]) {
    const proto = key === "relList" ? Object.getPrototypeOf(a) : Element.prototype;
    const {set} = Object.getOwnPropertyDescriptor(proto,key);
    const other = document.createElement("a");
    const list = other[key];
    const custom = {};
    let received;
    Object.defineProperty(list,"value",{set(v){received = v;}});
    set.call(other,custom);
    const same = received === custom;
    Object.defineProperty(other,key,{value:{}});
    const overridden = result(()=>set.call(other,"가림"));
    const blocked = document.createElement("a");
    Object.defineProperty(blocked[key],"value",{value:"읽기 전용"});
    forward.push([key,same,overridden,other[key].value,received === custom,result(()=>set.call(blocked,"거부"))]);
  }
  return {mutations,supported,failures,descriptors,clone,shadow,forward};
}

export function observeLinkText() {
  const a = document.createElement("a");
  const span = document.createElement("span");
  span.textContent = "안쪽";
  a.rel = "opener";
  a.appendChild(document.createTextNode("앞 "));
  a.appendChild(span);
  a.appendChild(document.createTextNode(" 뒤"));
  const nodes = a.childNodes;
  const text = [];
  function step(label,action) {
    let status = "ok";
    try { action(); } catch (e) { status = e.name; }
    text.push([label,status,a.text,a.textContent,nodes.length,span.parentNode === a,
      [...nodes].map(child=>[child.nodeType,child.textContent]),a.rel]);
  }
  step("중첩",()=>{});
  step("중첩 변경",()=>{span.textContent="변경";});
  const copy = a.cloneNode(true);
  text.push(["복제",copy.text,copy.childNodes.length,copy.rel]);
  step("복제 변경",()=>{copy.text="독립";});
  text.push(["사본",copy.text,copy.childNodes.length,copy.rel]);
  for (const v of ["새 본문",null,undefined,false,123,"","원문",Symbol()]) {
    step("대입 "+String(v),()=>{a.text=v;});
  }
  step("인수 생략",()=>Object.getOwnPropertyDescriptor(Object.getPrototypeOf(a),"text").set.call(a));
  step("변환 오류",()=>{a.text={toString(){throw new RangeError();}};});
  step("재진입",()=>{a.text={toString(){a.textContent="안쪽";return "바깥";}};});
  step("본문 제거",()=>{a.textContent=null;});
  Object.defineProperty(a,"textContent",{get(){throw Error();},set(){throw Error();}});
  a.text = "가림";
  text.push(["가림",a.text,nodes.length,nodes[0].data]);
  return text;
}
