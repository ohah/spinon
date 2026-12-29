function compareDom(){
  const checks=[],row=(name,...data)=>checks.push([name,...data]);
  const html='http://www.w3.org/1999/xhtml';
  const xml='http://www.w3.org/XML/1998/namespace',xmlns='http://www.w3.org/2000/xmlns/';
  const err=f=>{try{f();return '성공';}catch(e){return [e.name,e.code??null];}};
  const create=name=>document.createElementNS(html,name);
  const info=el=>[el.localName,el.nodeName,el.tagName,el.prefix,el.namespaceURI,el.ownerDocument===document];
  const ids=list=>Array.from(list,x=>x.id);
  const methods=['lookupNamespaceURI','lookupPrefix','isDefaultNamespace'];
  const lookup=node=>[[null,undefined,'','xml','xmlns','XML','z'].map(p=>node.lookupNamespaceURI(p)),
    [null,'',html,xml,xmlns,'urn:z'].map(ns=>node.lookupPrefix(ns)),
    [null,undefined,'',html,'urn:z'].map(ns=>node.isDefaultNamespace(ns))];
  row('서술자',[[Document.prototype,'createElementNS'],...methods.map(k=>[Node.prototype,k])].map(([p,k])=>{
    const d=Object.getOwnPropertyDescriptor(p,k);
    return [d.value.name,d.value.length,d.writable,d.configurable,d.enumerable];
  }));
  const make=document.createElementNS;
  row('생성 인수',err(()=>make.call(document)),err(()=>make.call(document,html)),
    err(()=>make.call({},html,'div')),err(()=>make.call(document,Symbol(),'div')),
    err(()=>make.call(document,html,Symbol())),err(()=>make.call(document,html,'div',Symbol())));
  const root=document.createElement('div'),first=document.createElement('DiV'),mixed=create('DiV');
  const lower=create('div'),text=document.createTextNode('사이');
  row('원본',info(first),info(mixed),info(lower),mixed instanceof Element,mixed.isConnected,mixed.parentNode);
  row('비교',first.isEqualNode(lower),first.isEqualNode(mixed),mixed.isEqualNode(create('DiV')));
  row('이름',['_a','X-2.b','한글','글자-1','별💙','P'].map(name=>info(create(name))));
  row('값 변환',info(create(null)),info(create(undefined)),info(create(true)));
  row('잘못된 이름',['','0','-a','1a','*','a b','a/','a>','a\n','a\0',':a','a:','a:1','a b:c'].map(name=>err(()=>create(name))));
  row('조합 오류',[[null,'p:b'],['','p:b'],[undefined,'p:b'],[html,'xml:lang'],
    [html,'xmlns:tag'],[html,'xmlns'],[xmlns,'name'],['urn:k','xmlns']].map(args=>err(()=>make.apply(document,args))));
  const args=[];
  const str=(key,value)=>({toString(){args.push(key);return value;}});
  const opts={get customElementRegistry(){args.push('registry');},get is(){args.push('is');}};
  row('옵션 순서',info(make.call(document,str('공간',html),str('이름','LI'),opts)),args.slice());
  row('옵션 오류',err(()=>make.call(document,html,'div',{customElementRegistry:{}})),
    err(()=>make.call(document,html,'div',{customElementRegistry:null,is:'custom-name'})),
    err(()=>make.call(document,html,'*',{is:Symbol()})),
    err(()=>make.call(document,html,'*',{get is(){throw new RangeError();}})));
  const abort={toString(){throw new URIError();}};
  row('변환 중단',err(()=>make.call(document,abort,str('이름2','div'),opts)),
    err(()=>make.call(document,html,abort,opts)),args.slice());
  const all=root.getElementsByTagName('*'),ordinary=root.getElementsByTagName('DiV');
  const exact=root.getElementsByTagNameNS(html,'DiV'),small=root.getElementsByTagNameNS('*','div');
  first.id='일반';mixed.id='혼합';lower.id='소문자';
  mixed.setAttribute('TITLE','같은 속성');
  root.append(first,text,mixed,lower);
  row('상속 속성',mixed.getAttribute('title'),mixed.getAttributeNS(null,'title'),mixed.getAttributeNames());
  row('태그 목록',ids(all),ids(ordinary),ids(exact),ids(small));
  row('유형 검색',ids(root.querySelectorAll('DIV')),ids(root.querySelectorAll('DiV')),
    mixed.matches('div'),mixed.matches('DiV'),mixed.matches('*'),lower.matches('DIV'));
  row('형제 유형',ids(root.querySelectorAll(':first-of-type')),ids(root.querySelectorAll(':last-of-type')),
    ids(root.querySelectorAll(':nth-of-type(2)')));
  const links=[create('A'),create('a')];
  for(const link of links)link.setAttribute('href','#a');
  row('링크',links.map(a=>[a.matches('a'),a.matches(':any-link'),a.matches(':link')]));
  row('복제',[mixed.cloneNode(true),document.importNode(mixed,true)].map(copy=>
    [info(copy),copy.isEqualNode(mixed),copy.parentNode,copy.id]));
  const copy=root.cloneNode(true);
  row('자손 복제',ids(copy.getElementsByTagName('div')),ids(copy.getElementsByTagNameNS(html,'DiV')),root.isEqualNode(copy));
  row('문서 조회',lookup(document));
  row('요소 조회',lookup(mixed));
  row('텍스트 조회',lookup(text));
  mixed.setAttribute('xmlns','urn:other');
  mixed.setAttribute('xmlns:z','urn:z');
  row('일반 속성',lookup(mixed));
  row('조회 인수',methods.map(k=>err(()=>text[k]())),methods.map(k=>err(()=>text[k](Symbol()))),
    methods.map(k=>err(()=>Node.prototype[k].call({},null))),methods.map(k=>err(()=>text[k](abort))));
  text.remove();
  row('분리',lookup(text));
  row('변환 중 연결',text.lookupNamespaceURI({toString(){mixed.append(text);return '';}}),text.parentNode===mixed);
  row('변환 중 분리',text.isDefaultNamespace({toString(){text.remove();return '';}}),text.parentNode===null);
  mixed.remove();
  row('부모 제거',ids(all),ids(ordinary),ids(exact),lookup(mixed));
  lower.replaceWith(mixed);
  row('교체',ids(all),ids(ordinary),ids(exact),ids(small));
  return {checks,later(){
    first.append(mixed);
    row('다시 연결',ids(all),ids(ordinary),ids(exact),mixed.parentNode===first);
    text.remove();
    row('뒤 조회',lookup(text),mixed.lookupNamespaceURI('xml'),mixed.namespaceURI);
  }};
}
