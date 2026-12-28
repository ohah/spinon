// 앱의 렌더러 권한을 획득한 세션과 DOM 소유 요소에서 실패 전후를 대조한다.
(() => {
  const host = spinon.__internal;
  const publish = host.claimRenderer();
  const id = host.readDocument(8,0).value;
  const attr = value=>({type:'setAttribute',node:id,name:'style',value});
  const check = (ok,reason)=>{ if(!ok)throw Error(reason); };
  const revision = ()=>JSON.stringify(host.commitDocumentBatch([]),(_,x)=>typeof x==='bigint'?String(x):x);
  const reject = (name,fn)=>{
    const before=revision();
    let bad;
    try {fn();} catch(e){bad=e.name;}
    check(bad===name,'오류 '+bad);
    check(revision()===before,'거부 중 문서 변경');
  };
  publish([{type:'createElement',id,namespace:'http://www.w3.org/1999/xhtml',name:'div'},
    attr('height:44px'),{type:'append',parent:0,node:id}]);
  const box = document.documentElement;
  const live = box.style;
  check(live.height==='44px','최초 선언');
  reject('InvalidStateError',()=>live.height='101px');
  reject('InvalidStateError',()=>live.setProperty('height','4px','important'));
  reject('InvalidStateError',()=>live.removeProperty('height'));
  reject('InvalidStateError',()=>box.style='width:14px');
  check(live.height==='44px'&&box.getAttribute('style')==='height:44px','원본 유지');
  publish([attr('height:68px')]);
  check(live.height==='68px'&&live===box.style,'기존 객체의 다음 조회');
  const node = document.createElement('div'),style=node.style;
  style.cssText='width: 2px; height: 1px;';
  style.setProperty('width','3px','IMPORTANT');
  check(style.item(0)==='width','단일 변경 순서');
  node.setAttribute('STYLE','width: 3px !important; height: 1px;');
  check(style.item(0)==='height','직접 속성 대입의 우선순위');
  const before=style.cssText;
  const tooBig='x'.repeat(1048577);
  reject('QuotaExceededError',()=>style.cssText=tooBig);
  reject('QuotaExceededError',()=>style.setProperty('--value',tooBig));
  reject('TypeError',()=>style.setProperty(Symbol(),tooBig));
  check(style.cssText===before,'거부 뒤 값 보존');
  style.setProperty('width','7px');
  check(style.width==='7px','다음 변경');
})();
