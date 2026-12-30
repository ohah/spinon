function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const head=document.head,el=document.createElement('style');
  const source='p{width:20px} b{height:2px}';
  el.textContent=source;
  el.disabled=true;
  const before=el.disabled;
  head.appendChild(el);
  const sheet=el.sheet,list=sheet.cssRules,one=list[0],two=list[1];
  const available=typeof sheet.insertRule==='function'&&typeof sheet.deleteRule==='function';
  row('편집 제공',available);
  if(!available)return rows;
  const reject=f=>{try{f();return '성공';}catch(e){return [e.name,e.code??0];}};
  row('기본값',before,el.disabled,sheet.disabled,sheet.insertRule.length,sheet.deleteRule.length);
  const at=sheet.insertRule(' /* 주석 */ #a, b{color:red; width: 18px} ',1);
  const added=list[at];
  row('사이',at,list.length,one===list[0],two===list[2],list===sheet.rules,
      added.selectorText,added.cssText,added.parentStyleSheet===sheet);
  row('기본 번호',sheet.insertRule('a{}'),list[0].cssText,list[1]===one,
      added===list[2],el.textContent===source,el.sheet===sheet);
  row('오류 순서',reject(()=>sheet.insertRule('bad',-1)),reject(()=>sheet.deleteRule(list.length)),
      reject(()=>sheet.insertRule('p{} b{}')),reject(()=>sheet.insertRule('x{} ;')),
      reject(()=>sheet.insertRule('bad')),reject(()=>sheet.insertRule('')));
  row('인수',reject(()=>sheet.insertRule()),reject(()=>sheet.deleteRule()),
      reject(()=>sheet.insertRule(Symbol())),reject(()=>sheet.deleteRule(0n)),
      reject(()=>sheet.insertRule.call({},'p{}')),reject(()=>sheet.deleteRule.call({},0)));
  row('원자성',list.length,one===list[1],two===list[3],added===list[2]);
  const order=[];
  const id=sheet.insertRule({toString(){order.push('문자');return 'small{}';}},
      {valueOf(){order.push('번호');return 4294967297;}});
  row('변환',order,id,list[2]===one,list[id].selectorText);
  row('삭제',sheet.deleteRule(1.9)===undefined,list[1]===one,added===list[2],two===list[3]);
  sheet.deleteRule(2);
  row('과거 규칙',added.parentStyleSheet,added.parentRule,added.cssText,added.selectorText,
      one.parentStyleSheet===sheet,two===list[2]);
  const tail=sheet.insertRule('@media screen { p { width: 28px } }',list.length);
  row('블록',tail,list[tail].type,list[tail].parentStyleSheet===sheet,list.length);
  sheet.insertRule('[title="}"]{width:4px} /* 끝 */',0);
  row('중괄호',list[0].selectorText,list[0].cssText,list.length);
  row('복제 직전',el.textContent,el.childNodes.length,el.sheet===sheet);
  sheet.disabled=true;
  row('시트 끄기',sheet.disabled,el.disabled,el.hasAttribute('disabled'),sheet===el.sheet);
  el.disabled=false;
  row('요소로 켜기',sheet.disabled,el.disabled,el.sheet===sheet,one===list[2]);
  const clone=el.cloneNode(true);
  head.appendChild(clone);
  row('복제',clone.isEqualNode(el),clone.sheet!==sheet,clone.sheet.cssRules.length,
      clone.sheet.cssRules[0].cssText,clone.textContent);
  clone.remove();
  el.disabled=true;
  el.firstChild.data=source;
  row('같은 원문',sheet.ownerNode,el.sheet!==sheet,el.disabled,sheet.disabled,
      el.sheet.cssRules.length,one.parentStyleSheet===sheet);
  const current=el.sheet;
  row('과거 시트',sheet.insertRule('em{}'),list[0].selectorText,current.cssRules.length);
  sheet.deleteRule(3);
  row('과거 시트 삭제',one.parentStyleSheet,list.length,el.sheet===current,el.textContent===source);
  current.insertRule('i{color:green}');
  el.remove();
  row('분리',current.ownerNode,el.sheet,current.cssRules.length);
  head.appendChild(el);
  row('재연결',el.sheet!==current,el.sheet.cssRules.length,el.textContent===source);
  const end=el.sheet;
  const other=end.insertRule({toString(){el.textContent='div{width:6px}';return 'b{}';}},0);
  row('변환 중 교체',other,end.ownerNode,end.cssRules.length,el.sheet.cssRules.length,el.sheet.cssRules[0].selectorText);
  el.remove();
  const ns=document.createElement('style');
  ns.textContent='@namespace x url("urn:x"); p {width:20px}';
  head.appendChild(ns);
  const names=ns.sheet,original=names.cssRules[0];
  row('이름공간 삭제 거절',original.type,reject(()=>names.deleteRule(0)),
      names.cssRules[0]===original,names.cssRules.length);
  row('이름공간 삽입 거절',reject(()=>names.insertRule('@namespace y url("urn:y");',0)),
      reject(()=>names.insertRule('b{}',0)),reject(()=>names.insertRule('@charset "UTF-8";',0)));
  names.deleteRule(1);
  row('이름공간만 남은 시트',names.deleteRule(0)===undefined,original.parentStyleSheet,names.cssRules.length);
  ns.remove();
  row('복원',document.styleSheets.length);
  return rows;
}
