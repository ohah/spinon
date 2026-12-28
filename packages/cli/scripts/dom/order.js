function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=f=>{
    try {f();return null;}
    catch(e){return [e.name,e.code??null,e instanceof DOMException,Object.hasOwn(e,'code')];}
  };
  function constants(ctor){
    const names=Object.keys(ctor).filter(name=>/^[A-Z_]+$/.test(name)).sort();
    return names.map(name=>{
      const info=target=>{
        const d=Object.getOwnPropertyDescriptor(target,name);
        return d&&[d.value,d.enumerable,d.configurable,d.writable];
      };
      return [name,info(ctor),info(ctor.prototype)];
    });
  }
  row('노드 상수',constants(Node));
  row('예외 상수',constants(DOMException));
  const labels=['IndexSize','DOMStringSize','HierarchyRequest','WrongDocument','InvalidCharacter',
    'NoDataAllowed','NoModificationAllowed','NotFound','NotSupported','InUseAttribute',
    'InvalidState','Syntax','InvalidModification','Namespace','InvalidAccess','Validation',
    'TypeMismatch','Security','Network','Abort','URLMismatch','QuotaExceeded','Timeout',
    'InvalidNodeType','DataClone'];
  row('이름과 번호',labels.map(label=>new DOMException('',label+'Error').code));
  row('등록 외',new DOMException().code,['','Error','NoSuchError','aborterror','toString',
    'NotFoundError ','constructor','__proto__'].map(name=>new DOMException('오류',name).code));
  const descriptor=Object.getOwnPropertyDescriptor(DOMException.prototype,'code');
  const e=new DOMException('실패','NotFoundError');
  row('읽기 전용',descriptor.enumerable,descriptor.configurable,typeof descriptor.set,
    Reflect.set(e,'code',30),e.code,Object.hasOwn(e,'code'),error(()=>descriptor.get.call({})));
  Object.defineProperty(e,'name',{value:'AbortError'});
  row('이름 가림',e.name,e.code,descriptor.get.call(e),e.NOT_FOUND_ERR);
  const seen=[];
  const convert=(key,value)=>({toString(){seen.push(key);return value;}});
  const named=new DOMException(convert('본문','불가'),convert('이름','InUseAttributeError'));
  row('변환 순서',seen,named.name,named.message,named.code,error(()=>new DOMException('a',Symbol())));
  const reason=AbortSignal.abort().reason;
  row('취소',reason.name,reason.code,Object.hasOwn(reason,'code'));
  row('시간 측정',error(()=>performance.measure('없는 시각','시작 없음')));
  row('타입 오류',error(()=>crypto.getRandomValues(new Float32Array(1))));
  const root=document.getElementById('app'),box=document.createElement('div');
  const a=document.createElement('p'),b=document.createElement('span'),c=document.createElement('div');
  const x=document.createTextNode('앞'),y=document.createTextNode('뒤');
  box.appendChild(a);
  box.appendChild(b);
  a.appendChild(x);
  b.appendChild(y);
  const pos=(u,v)=>u.compareDocumentPosition(v);
  const pair=(u,v)=>[pos(u,v),pos(v,u)];
  row('오류 번호',error(()=>box.appendChild(box)),error(()=>box.removeChild(c)),
    error(()=>box.setAttribute('bad name','x')),error(()=>box.querySelector('[')));
  row('종류',box.ELEMENT_NODE,x.TEXT_NODE,document.DOCUMENT_NODE,Element.ATTRIBUTE_NODE,
    Node.compareDocumentPosition,Node.prototype.compareDocumentPosition.length,Node.prototype.getRootNode.length);
  row('앱 루트',document.getRootNode()===document,root.getRootNode()===document,pair(document,root));
  row('분리 루트',x.getRootNode()===box,b.getRootNode({composed:true})===box,
    c.getRootNode(null)===c,y.getRootNode(undefined)===box);
  row('자신',pos(a,a),pos(x,x),pos(document,document));
  row('조상',pair(box,a),pair(a,x),pair(box,y));
  row('분기',pair(a,b),pair(x,b),pair(a,y),pair(x,y));
  const detached=pair(x,c);
  const split=([u,v])=>[u===35||u===37,(u^v)===6,(u&33)===33,(v&33)===33];
  row('서로 다른 트리',split(detached),split(pair(document,b)),pos(x,c)===pos(x,c));
  row('잘못된 인수',error(()=>pos(x,null)),error(()=>pos(x,{})),
    error(()=>x.compareDocumentPosition()),error(()=>Node.prototype.compareDocumentPosition.call({},y)),
    error(()=>Node.prototype.getRootNode.call({})),error(()=>x.getRootNode(1)));
  box.insertBefore(b,a);
  row('순서 반전',pair(x,y),pair(b,a),pair(y,a));
  b.appendChild(x);
  row('다른 부모',pair(x,y),pair(x,b),pair(x,a));
  const reads=[];
  const changed=x.getRootNode({get composed(){reads.push('이동');c.appendChild(b);return true;}});
  row('옵션 중 이동',reads,changed===c,pair(y,x),split(pair(b,a)));
  row('옵션 오류',error(()=>x.getRootNode({get composed(){throw new RangeError();}})),x.getRootNode()===c);
  box.appendChild(c);
  Object.defineProperty(c,'parentNode',{get(){throw Error('가려진 부모');}});
  row('다시 연결',y.getRootNode()===box,pair(y,a),pair(box,x));
  box.removeChild(c);
  const prior=pos(box,x);
  return {checks,later(){
    row('다음 작업',x.getRootNode()===c,prior===pos(box,x),pair(b,c),split(pair(box,x)));
  }};
}
