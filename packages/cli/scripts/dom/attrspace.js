function compareDom(){
  const checks=[],row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const el=document.createElement('div');
  const proto=Element.prototype;
  const methods=['getAttributeNS','hasAttributeNS','removeAttributeNS'];
  const html='http://www.w3.org/1999/xhtml';
  const read=(space,key)=>[el.getAttributeNS(space,key),el.hasAttributeNS(space,key)];
  const drop=(space,key)=>el.removeAttributeNS(space,key)===undefined;
  row('형식',methods.map(key=>{
    const d=Object.getOwnPropertyDescriptor(proto,key);
    return [d.value.name,d.value.length,d.enumerable,d.writable,d.configurable];
  }));
  row('누락',methods.map(k=>error(()=>el[k]())),methods.map(k=>error(()=>el[k](null))));
  row('수신',methods.map(k=>error(()=>el[k].call(document,null,'id'))));
  row('기호',methods.map(k=>error(()=>el[k](Symbol(),'id'))),
    methods.map(k=>error(()=>el[k](html,Symbol()))));
  row('빈 요소',read(null,'title'),drop(null,'title'),el.hasAttributes());
  el.setAttribute('TITLE','제목😀');
  el.setAttribute('x','');
  el.setAttribute('a:b','둘');
  el.setAttribute('data-size','5');
  el.setAttribute('aria-label','제목');
  el.className='가 나';
  row('빈 이름공간',[null,undefined,''].map(ns=>read(ns,'title')));
  row('다른 이름공간',[html,'*','null','undefined','urn:a'].map(ns=>read(ns,'title')));
  row('정확한 철자',el.getAttribute('TITLE'),read(null,'TITLE'),read(null,'Title'));
  row('빈 값',read('','x'),read('','y'));
  row('콜론',read(null,'a:b'),read('a','b'),read(null,'b'));
  row('미일치',['','*','a b','\0','\ud800','a'.repeat(1025)].map(k=>[...read(null,k),drop('',k)]));
  row('제거 생략',drop('*','title'),drop(html,'title'),drop(null,'TITLE'),el.getAttributeNames());
  el.setAttribute('null','영');
  el.setAttribute('undefined','하나');
  row('이름 변환',read(null,null),read('',undefined),drop(null,undefined),read(null,'undefined'));
  const order=[];
  const arg=(n,value)=>({toString(){order.push(n);return value;}});
  row('인수 순서',el.getAttributeNS(arg(1,''),arg(2,'x')),
    el.hasAttributeNS(arg(3,'다른'),arg(4,'x')),drop(arg(5,''),arg(6,'x')),order.slice(),read(null,'x'));
  const abort={toString(){throw new RangeError();}};
  row('예외',error(()=>el.removeAttributeNS(abort,arg(7,'title'))),
    error(()=>el.removeAttributeNS(null,abort)),order.slice(),read(null,'title'));
  row('변환 중 쓰기',el.getAttributeNS(null,{toString(){el.setAttribute('TITLE','바뀜');return 'title';}}));
  row('변환 중 추가',drop(null,{toString(){el.id='임시';return 'id';}}),el.id,el.hasAttribute('id'));
  const copy=el.cloneNode(true);
  const data=el.dataset,classes=el.classList;
  row('복제',copy.getAttributeNS(null,'title'),copy.isEqualNode(el),copy.getAttributeNames());
  row('사용자 데이터',data.size,drop('','data-size'),data.size===undefined,copy.dataset.size);
  row('클래스',classes.length,drop(null,'class'),classes.length,copy.classList.length);
  row('접근성',el.ariaLabel,drop(null,'aria-label'),el.ariaLabel,copy.ariaLabel);
  row('남은 이름',el.getAttributeNames(),copy.isEqualNode(el),read(null,'title'));
  row('두 번 제거',drop(undefined,'title'),drop(null,'title'),read(null,'title'),el.getAttributeNames());
  el.setAttribute('TITLE','마지막');
  row('재삽입',read('','title'),el.getAttributeNames(),copy.getAttributeNS('','title'));
  const style=el.style;
  style.width='17px';
  row('인라인',style.width,read(null,'style'),drop(null,'STYLE'),style.length);
  row('스타일 제거',drop(null,'style'),read(null,'style'),style.length,style===el.style);
  const limit='t'.repeat(1024);
  el.setAttribute(limit,'경계값');
  row('이름 길이',read(null,limit),drop(null,limit+'x'),read(null,limit),drop(null,limit),read(null,limit));
  return {checks,later(){
    row('다음 작업',read(null,'title'),drop(null,'a:b'),el.getAttributeNames(),copy.getAttributeNS(null,'a:b'));
  }};
}
