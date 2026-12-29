function compareDom(){
  const checks=[],trace=[];
  const row=(...values)=>checks.push(values);
  function error(fn){try{fn();return 'ok';}catch(e){return e.name;}}
  const empty=new CustomEvent('open');
  const detail={value:1};
  const flags={bubbles:true,cancelable:true,composed:true,detail};
  const target=document.createElement('button'),parent=document.createElement('div');
  parent.appendChild(target);
  const get=Object.getOwnPropertyDescriptor(CustomEvent.prototype,'detail').get;
  row('종류',empty instanceof Event,empty instanceof CustomEvent,
    new Event('x') instanceof CustomEvent,Object.prototype.toString.call(empty));
  row('기본값',empty.type,empty.detail,empty.cancelBubble,empty.returnValue,empty.srcElement,empty.isTrusted);
  row('서명',CustomEvent.length,empty.initEvent.length,empty.initCustomEvent.length);
  row('생성 오류',error(()=>new CustomEvent()),error(()=>new CustomEvent(Symbol())),
      error(()=>new CustomEvent('x',1)),error(()=>new CustomEvent('x',null)));
  row('수신자',error(()=>get.call(new Event('x'))),error(()=>empty.initCustomEvent.call(new Event('x'),'x')),
      error(()=>empty.initEvent.call({},'x')),error(()=>empty.initCustomEvent()),error(()=>empty.initEvent()));
  const converted=[];
  const type={toString(){converted.push('type');return 'value';}};
  row('잘못된 사전',error(()=>new Event(type,1)),error(()=>new CustomEvent(type,false)),converted);
  const read=[];
  const probe=new CustomEvent({toString(){read.push('type');return 'data';}},
    new Proxy(flags,{get(data,key){read.push(key);return data[key];}}));
  row('순서',probe.type,read,probe.detail===detail);
  row('읽기 예외',error(()=>new CustomEvent('x',{get detail(){throw new RangeError();}})));
  const values=[undefined,null,false,0,-0,NaN,'',Symbol(),1n,detail];
  row('원본',values.map(detail=>Object.is(new CustomEvent('x',{detail}).detail,detail===undefined?null:detail)));
  row('초기화',values.map(detail=>{
    empty.initCustomEvent('x',true,true,detail);
    return Object.is(empty.detail,detail===undefined?null:detail);
  }));
  row('별도 속성',new UIEvent('open',{detail:7}).detail,
    error(()=>get.call(new UIEvent('open'))),error(()=>Reflect.apply(get,{},[])));
  const e=new CustomEvent('choose',flags),stamp=e.timeStamp;
  function state(){
    return [e.type,e.bubbles,e.cancelable,e.composed,e.detail===detail,e.cancelBubble,
      e.returnValue,e.defaultPrevented,e.isTrusted,e.srcElement===target,e.target===target,
      e.timeStamp===stamp,e.eventPhase];
  }
  parent.addEventListener('choose',event=>trace.push(['parent',event.detail.value]));
  target.addEventListener('choose',event=>{
    event.detail.value++;
    event.cancelBubble=true;
    event.cancelBubble=false;
    event.returnValue=false;
    event.returnValue=true;
    event.initCustomEvent('unused',false,false,null);
    event.initEvent('ignored');
    trace.push(['child',state(),error(()=>event.initCustomEvent(Symbol()))]);
  });
  target.addEventListener('choose',event=>trace.push(['other',event===e,event.detail.value]));
  row('최초',state());
  row('전송',target.dispatchEvent(e),trace.splice(0),state());
  e.initEvent('reused',true,true);
  row('일반 초기화',state());
  parent.addEventListener('reused',event=>trace.push([event.detail===detail,event.srcElement===target]));
  row('부모',target.dispatchEvent(e),trace.splice(0));
  e.initCustomEvent('new');
  row('인수 생략',state(),e.detail);
  const replacement={value:5};
  e.initCustomEvent('replacement',true,true,replacement);
  row('교체',state(),e.detail===replacement);
  const parentResult=parent.dispatchEvent(e);
  row('대상 변경',parentResult,e.srcElement===parent,e.target===parent);
  for(const [name,cancelable,passive] of [
    ['수동 취소',true,true],['일반 취소',true,false],['취소 불가',false,false],
  ]){
    const x=new Event('flag',{cancelable,bubbles:true});
    x.stopPropagation=x.preventDefault=()=>trace.push('override');
    target.addEventListener('flag',ev=>{
      ev.returnValue=0;
      trace.push(ev.returnValue,ev.defaultPrevented);
      ev.cancelBubble=1;
    },{passive,once:true});
    parent.addEventListener('flag',()=>trace.push('parent'),{once:true});
    row(name,cancelable,passive,target.dispatchEvent(x),trace.splice(0),x.cancelBubble,x.returnValue);
  }
  for(const [name,current] of [
    ['단일 대상',new EventTarget()],['노드 대상',target],['중단 신호',new AbortController().signal],
  ]){
    const later=()=>trace.push('later');
    current.addEventListener('count',()=>trace.push('first'));
    current.addEventListener('count',()=>{trace.push('capture');current.addEventListener('count',later);},true);
    current.dispatchEvent(new CustomEvent('count'));
    trace.push('/');
    current.dispatchEvent(new CustomEvent('count'));
    row(name,trace.splice(0));
  }
  const x=new Event('before',{cancelable:true});
  x.stopImmediatePropagation();
  x.preventDefault();
  x.initEvent('after');
  target.addEventListener('after',()=>trace.push('after'));
  row('중단 해제',target.dispatchEvent(x),trace.splice(0),x.returnValue);
  return {checks,later(){
    row('다음 작업',detail.value,e.detail===replacement,e.srcElement===parent,e.currentTarget,e.composedPath());
  }};
}
