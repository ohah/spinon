// 실제 HTML 요소·문서·전역에서 같은 프로퍼티를 읽고 이벤트를 전송한다.
export function observeEventHandlers() {
  const div = document.createElement("div");
  const targets = [div, document, globalThis];
  const protos = [HTMLElement.prototype,Document.prototype,globalThis];
  const names = proto=>Object.getOwnPropertyNames(proto).filter(key=>key.startsWith("on")).sort();
  const attempt = fn=>{try{return fn();}catch(error){return error.name;}};
  const special = {onwebkitanimationstart:"webkitAnimationStart",onwebkitanimationiteration:"webkitAnimationIteration",
    onwebkitanimationend:"webkitAnimationEnd",onwebkittransitionend:"webkitTransitionEnd"};
  const fields = [], receivers = [], values = [];
  for(const [i,proto] of protos.entries()) {
    const target = targets[i];
    const keys = i===2 ? names(HTMLElement.prototype).filter(key=>Object.hasOwn(proto,key)) : names(proto);
    for(const key of keys) {
      const d = Object.getOwnPropertyDescriptor(proto,key);
      const before = target[key];
      const calls = [];
      const type = special[key] ?? key.slice(2);
      function fn(event) {
        calls.push([this===target,event.target===target,event.currentTarget===target,
          event.type,event.eventPhase,arguments.length,event.isTrusted]);
        return false;
      }
      target[key] = fn;
      const same = target[key]===fn;
      const lower = special[key] ? target.dispatchEvent(new Event(key.slice(2),{cancelable:true})) : null;
      const event = new Event(type,{cancelable:true});
      const result = target.dispatchEvent(event);
      target[key] = null;
      const next = target.dispatchEvent(new Event(type,{cancelable:true}));
      fields.push([i,key,before===null,d.enumerable,d.configurable,d.get.length,d.set.length,
        i===2&&key==="onerror"?null:[d.get.name,d.set.name],same,lower,result,event.defaultPrevented,next,calls]);
      target[key] = before;
    }
    const d = Object.getOwnPropertyDescriptor(proto,"onclick");
    if(!d) continue;
    for(const receiver of [null,undefined,{},Object.create(proto),...targets]) {
      receivers.push([i,attempt(()=>d.get.call(receiver)===null),attempt(()=>d.set.call(receiver,null)===undefined)]);
    }
    const log=[];
    const object = {handleEvent(){log.push("객체");}};
    for(const value of [object,[],new Boolean(false),null,undefined,false,1,0n,Symbol(),"log.push('문자열')"]) {
      target.onclick=()=>log.push("이전");
      target.onclick=value;
      const read=target.onclick;
      target.dispatchEvent(new Event("click"));
      values.push([i,read===null,read===value,log.splice(0)]);
    }
    target.onclick=()=>{};
    values.push([i,attempt(()=>d.set.call(target)===undefined),target.onclick===null]);
    target.onclick=null;
  }
  return {fields,receivers,values};
}

export function observeHandlerOrder() {
  const order=[], cancelled=[], nested=[], changes=[], clicks=[];
  function send(el,type="click",cancelable=true) {
    const e=new Event(type,{cancelable,bubbles:true});
    const ok=el.dispatchEvent(e);
    return [ok,e.defaultPrevented,e.returnValue,e.currentTarget===null,e.eventPhase];
  }
  const el=document.createElement("button");
  const same=function(e){order.push(["같음",this===el,e.currentTarget===el,e.defaultPrevented]);return false;};
  el.addEventListener("click",same);
  el.onclick=same;
  el.addEventListener("click",e=>order.push(["끝",e.defaultPrevented]));
  el.addEventListener("click",()=>order.push("캡처"),true);
  order.push(send(el));
  el.removeEventListener("click",same);
  el.onclick=()=>order.push("교체");
  order.push(send(el));
  el.onclick=null;
  el.onclick=()=>order.push("다시");
  order.push(send(el));
  el.onclick={};
  el.addEventListener("click",()=>order.push("마지막"));
  el.onclick=()=>order.push("객체 뒤");
  order.push(send(el));
  const a=document.createElement("a");
  for(const result of [true,false,null,0,"",undefined,new Boolean(false),Promise.resolve(false)]) {
    a.onclick=()=>result;
    cancelled.push([send(a),send(a,"click",false)]);
  }
  const ev=new Event("click",{cancelable:true});
  ev.preventDefault=()=>{throw Error("가린 메서드");};
  a.onclick=()=>false;
  cancelled.push([a.dispatchEvent(ev),ev.defaultPrevented]);
  const b=document.createElement("button");
  let inner=false;
  b.onclick=function(){
    nested.push("바깥");
    this.onclick=()=>nested.push("안쪽");
    if(!inner){inner=true;send(this);}
  };
  b.addEventListener("click",()=>nested.push("뒤"));
  send(b);
  for(const mode of ["replace","remove","again","capture","add","stop"]){
    const item=document.createElement("span"), log=[];
    item.addEventListener("input",e=>{
      log.push("앞");
      if(mode==="remove"||mode==="again")item.oninput=null;
      if(mode==="stop")e.stopImmediatePropagation();
      if(mode!=="remove")item.oninput=()=>log.push("새");
    },{once:true,capture:mode==="capture"});
    if(mode!=="capture"&&mode!=="add")item.oninput=()=>log.push("이전");
    item.addEventListener("input",()=>log.push("뒤"));
    send(item,"input");log.push("/");send(item,"input");
    changes.push([mode,log]);
  }
  const parent=document.createElement("div"),button=document.createElement("button");
  parent.appendChild(button);
  button.onclick=function(e){clicks.push([this===button,e.type,e.isTrusted,e.eventPhase]);return false;};
  parent.onclick=function(e){clicks.push([this===parent,e.target===button,e.defaultPrevented,e.eventPhase]);};
  button.click();
  button.onclick=null;
  button.click();
  for (const current of [document,globalThis]) {
    const log=[];
    current.onclick=()=>{log.push("처리기");return false;};
    current.addEventListener("click",e=>log.push(["일반",e.defaultPrevented]),{once:true});
    current.addEventListener("click",e=>log.push(["캡처",e.defaultPrevented]),{once:true,capture:true});
    changes.push([current===document?"문서":"전역",log,send(current,"click",true)]);
    current.onclick=null;
  }
  return {order,cancelled,nested,changes,clicks};
}
