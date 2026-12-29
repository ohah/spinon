function compareDom(){
  const checks=[],row=(name,...values)=>checks.push([name,...values]);
  const html='http://www.w3.org/1999/xhtml';
  const make=document.createElement;
  const info=e=>[e.localName,e.tagName,e.nodeName,e.prefix,e.namespaceURI,e.ownerDocument===document,e.isConnected];
  const error=fn=>{try{fn();return '성공';}catch(e){return [e.name,e.code??null];}};
  const create=name=>make.call(document,name);
  const names=list=>Array.from(list,el=>el.localName);
  const d=Object.getOwnPropertyDescriptor(Document.prototype,'createElement');
  row('서술자',d.value.name,d.value.length,d.writable,d.enumerable,d.configurable);
  row('인수',error(()=>make.call(document)),error(()=>create(Symbol())),error(()=>create({toString(){throw new URIError();}})));
  row('값 변환',[undefined,null,true,false,{},0].map(n=>{try{return info(create(n));}catch(e){return e.name;}}));
  row('일반 이름',['H1','My-Widget','X.Y_Z','AΩÆ','글AV','ÁLÖ','한글-1','_X','💙A'].map(n=>info(create(n))));
  row('콜론',[':',':A','A:','A:B','A::B','XML:NS','xmlns'].map(n=>info(create(n))));
  row('영문 시작',['a=','a!','a*','a?','a"','a<','a\u0001','a\\','a&b'].map(n=>info(create(n))));
  row('잘못된 시작',['','0a','-a','.a','*','?','<',' a'].map(n=>error(()=>create(n))));
  row('잘못된 끝',['a/','a>','a\0','a\t','a\n','a\f','a\r','a ','한A?','_a<',':a!','글\n'].map(n=>error(()=>create(n))));
  row('기본 옵션',[undefined,null,false,true,3,'x-tag',{}, {is:undefined}].map(o=>info(make.call(document,'SPAN',o))));
  const steps=[];
  const name={toString(){steps.push('이름');return '한A';}};
  const options={get customElementRegistry(){steps.push('레지스트리');},get is(){steps.push('종류');}};
  row('수신자',error(()=>make.call({},name,options)),steps.slice());
  row('변환',info(make.call(document,name,options)),steps.slice());
  row('이름 오류',error(()=>make.call(document,'3',options)),steps.slice());
  row('옵션 예외',error(()=>make.call(document,'?',{get is(){throw new RangeError();}})),
    error(()=>make.call(document,'*',{is:Symbol()})),error(()=>make.call(document,'div',Symbol())),
    error(()=>make.call(document,'div',{customElementRegistry:{}})),
    error(()=>make.call(document,'button',{customElementRegistry:null,is:'x-button'})));
  row('이름 예외',error(()=>make.call(document,{toString(){throw new EvalError();}},options)),steps.slice());
  const root=create('div'),first=create('한A'),second=create('한a'),mixed=document.createElementNS(html,'한A');
  const other=create('a:b');
  first.setAttribute('TITLE','문서');
  root.append(first,second,mixed,other);
  const found=root.getElementsByTagName('한A'),exact=root.getElementsByTagNameNS(html,'한A');
  row('자손',names(root.children),names(found),names(exact),names(root.getElementsByTagName('A:B')));
  row('검색',found[0]===first,found[1]===second,exact[0]===mixed,other.prefix,first.getAttribute('title'));
  row('동등성',second.isEqualNode(create('한A')),second.isEqualNode(mixed),first.isEqualNode(second));
  const copied=root.cloneNode(true);
  row('복제',root.isEqualNode(copied),names(copied.children),names(copied.getElementsByTagName('한a')));
  const inserted=make.call(document,'_D',{get is(){first.remove();return undefined;}});
  row('옵션 중 분리',names(found),names(exact),first.parentNode,info(inserted));
  root.append(first,inserted);
  row('재연결',names(found),found[1]===first,names(root.children));
  return {checks,later(){
    mixed.remove();
    row('뒤 조회',names(found),names(exact),names(root.children),names(copied.children));
  }};
}
