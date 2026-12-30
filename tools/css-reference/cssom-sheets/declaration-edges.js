function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values),el=document.createElement('style');
  const tag=x=>Object.prototype.toString.call(x);
  el.textContent='p { width: 15px !important; height: 14px }';
  document.head.appendChild(el);
  const sheet=el.sheet,list=sheet.cssRules,one=list[0],style=one.style;
  row('초기 중요도',style.cssText,one.cssText,style[0],style[1]);
  row('객체 이름',tag(style),tag(el.style),tag(getComputedStyle(el)));
  const index=sheet.insertRule('a { width: 5px; & > b { height: 23px } }',1);
  const nested=list[index],d=nested.style;
  row('중첩',d.width,d.height,d.length,nested.cssText);
  d.cssText='height: 12px';
  row('부모 선언 변경',d.cssText,nested.cssText,d.parentRule===nested);
  d.cssText='';
  nested.selectorText='h2';
  row('부모 비움',d.length,nested.cssText,nested.selectorText);
  const other=list[sheet.insertRule('[title="{"] { --key:"}"; width:5px; }',2)];
  const value=other.style;
  value.width='18px';
  row('괄호',value.getPropertyValue('--key'),value.width,other.selectorText,other.cssText);
  const old=other.cssText;
  const invalid={toString(){throw TypeError('거절');}};
  const failure=f=>{try{f();return '성공';}catch(e){return e.name;}};
  row('변환 실패',failure(()=>other.selectorText=invalid),failure(()=>value.cssText=invalid),
      failure(()=>value.setProperty('width',invalid)),other.cssText===old);
  sheet.deleteRule(2);
  other.style='width: 29px';
  row('삭제 후 전달',other.style===value,other.cssText,other.parentStyleSheet,value.parentRule===other);
  el.textContent='@namespace x url("urn:x"); x|p{width:21px}';
  const named=el.sheet.cssRules[1];
  el.sheet.deleteRule(1);
  row('삭제 후 첫 읽기',named.style.width,named.selectorText,named.parentStyleSheet);
  el.remove();
  return rows;
}
