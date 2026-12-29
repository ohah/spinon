function compareDom(){
  const checks=[],row=(name,...args)=>checks.push([name,...args]);
  const html='http://www.w3.org/1999/xhtml';
  const errors=fn=>{try{fn();return '성공';}catch(error){return error.name;}};
  const element=(name,id)=>{
    const value=document.createElement(name);
    value.id=id;
    return value;
  };
  const root=element('DIV','기준'),one=element('sPaN','가'),two=element('span','나');
  const sub=element('div','그룹'),last=element('a','끝'),text=document.createTextNode('글');
  const names=list=>Array.from(list,entry=>entry.id);
  const method=Element.prototype.getElementsByTagNameNS;
  const ns=(space,local)=>method.call(root,space,local);
  const uri=Object.getOwnPropertyDescriptor(Element.prototype,'namespaceURI');
  const prefix=Object.getOwnPropertyDescriptor(Element.prototype,'prefix');
  row('필드',one.namespaceURI,one.prefix,one.localName,one.tagName,root.namespaceURI===html);
  row('대상',typeof document.namespaceURI,typeof text.namespaceURI,uri.enumerable,prefix.enumerable,
    typeof uri.set,typeof prefix.set);
  row('형식',method.name,method.length,document.getElementsByTagNameNS.length);
  const all=ns('*','*'),spans=ns(html,'span'),upper=ns('*','SPAN'),none=ns(null,'span');
  row('종류',all instanceof HTMLCollection,Object.prototype.toString.call(spans),all.length,spans.item(0));
  row('문서',document.getElementsByTagNameNS(html,'*')[0]===document.documentElement,
    document.getElementsByTagNameNS('*','spinon-unrelated-8127').length);
  row('캐시',spans===ns(html,'span'),all===ns('*','*'),all===root.getElementsByTagName('*'),
    all===ns(html,'*'),spans===ns('*','span'),spans===root.getElementsByTagName('span'));
  row('정규화',none===ns('','span'),none===ns(undefined,'span'),none===ns('null','span'));
  row('구분',ns('a','b:c')===ns('a:b','c'),ns('n','ullspan')===none,ns('x','*')===ns('y','*'));
  row('개수 오류',errors(()=>root.getElementsByTagNameNS()),errors(()=>document.getElementsByTagNameNS(html)),
    errors(()=>method.call(root,null)));
  row('수신 오류',errors(()=>method.call(document,html,'*')),
    errors(()=>document.getElementsByTagNameNS.call(root,html,'*')),
    errors(()=>uri.get.call(text)),errors(()=>prefix.get.call(document)));
  row('변환 오류',errors(()=>ns(Symbol(),'*')),errors(()=>ns('*',Symbol())));
  const order=[],arg=(value,id)=>({toString(){order.push(id);return value;}});
  row('변환 순서',ns(arg(html,1),arg('span',2))===spans,order.slice());
  root.append(text,one,sub,last);
  sub.append(two);
  row('자손',names(all),names(spans),names(upper),names(none));
  row('별표',names(ns(html,'*')),names(ns('*','span')),names(ns('*','div')));
  row('빈 값',ns('','*').length,ns('*','').length,ns('*',undefined).length,ns('*',null).length);
  row('다른 이름공간',ns('http://www.w3.org/2000/svg','*').length,ns(html.toUpperCase(),'span').length);
  row('철자',names(root.getElementsByTagName('SPAN')),names(ns(html,'SPAN')),names(ns('*','Span')));
  row('참조',spans[0]===one,spans.namedItem('나')===two,spans.item(2),spans[2]===undefined);
  const nested=sub.getElementsByTagNameNS(html,'span');
  row('범위',names(nested),nested===spans,one.getElementsByTagNameNS('*','span').length);
  sub.prepend(one);
  row('이동',names(nested),names(spans),names(all));
  sub.remove();
  row('분리',names(nested),names(spans),names(all),spans.namedItem('가'));
  root.prepend(sub);
  one.id='변경';
  row('재삽입',names(spans),spans.namedItem('가'),spans.namedItem('변경')===one);
  const clone=sub.cloneNode(true);
  const copy=clone.getElementsByTagNameNS('*','*');
  row('복제',names(copy),copy[0]===one,copy[0].namespaceURI,copy[0].prefix);
  two.remove();
  row('제거',names(spans),names(nested),names(copy),names(all));
  return {checks,later(){
    row('다음 작업',spans===ns(html,'span'),names(nested),names(spans),names(upper));
  }};
}
