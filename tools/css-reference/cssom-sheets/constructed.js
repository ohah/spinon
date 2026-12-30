function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const err=f=>{try{f();return '성공';}catch(e){return [e.name,e.code??0];}};
  const doc=document.styleSheets,n=doc.length;
  let sheet;
  try{sheet=new CSSStyleSheet();}catch{}
  row('생성 제공',!!sheet&&typeof sheet.replaceSync==='function');
  if(!rows[0][1])return rows;
  const list=sheet.cssRules;
  row('형식',sheet instanceof StyleSheet,sheet instanceof CSSStyleSheet,CSSStyleSheet.length,
    sheet.replaceSync.length,sheet.replace.length,Object.prototype.toString.call(sheet));
  row('초기',sheet.ownerNode,sheet.parentStyleSheet,sheet.ownerRule,sheet.href,sheet.title,sheet.type,sheet.disabled);
  row('목록',list===sheet.rules,list===sheet.cssRules,list instanceof CSSRuleList,list.length,doc.length===n);
  const source='p{width:12px;&.blue{color:blue}} @media all{b{height:8px}}';
  row('교체',sheet.replaceSync(source)===undefined,list===sheet.cssRules,list.length,list[0].selectorText,
    list[0].style.width,list[1].conditionText);
  const first=list[0],nested=first.cssRules[0],group=list[1],inner=group.cssRules[0];
  row('참조',first.parentStyleSheet===sheet,first.parentRule,nested.parentStyleSheet===sheet,nested.parentRule===first,inner.parentStyleSheet===sheet);
  sheet.disabled=true;
  row('정지',sheet.disabled,sheet.insertRule('a { color:red }',1),list.length,list[0]===first,list[2]===group);
  group.insertRule('div{width:1px}');
  row('수정',group.cssRules[1]===inner,group.cssRules[0].parentStyleSheet===sheet,sheet.deleteRule(1)===undefined,list.length);
  sheet.replaceSync(source);
  row('같은 본문',list===sheet.cssRules,list.length,list[0]===first,list[1]===group,sheet.disabled);
  row('이전 참조',first.parentStyleSheet===sheet,nested.parentStyleSheet===sheet,nested.parentRule===first,
    group.parentStyleSheet===sheet,inner.parentRule===group,inner.parentStyleSheet===sheet);
  first.style.width='81px';
  nested.selectorText='> div';
  row('이전 수정',first.style.width,nested.selectorText,list[0].style.width,list[0].cssRules[0].selectorText);
  const last=list[0];
  sheet.replaceSync('');
  row('비우기',list.length,last.parentStyleSheet===sheet,sheet.cssRules===list);
  sheet.replaceSync('@@ bad {} b{width:17px; invalid: x} a{color: red}');
  row('구문 복원',list.length,Array.from(list,r=>r.cssText));
  const before=list[0];
  row('오류',err(()=>sheet.replaceSync()),err(()=>sheet.replaceSync(Symbol())),err(()=>sheet.replaceSync.call({},'')),list[0]===before);
  const owned=doc[0];
  row('요소 시트',err(()=>owned.replaceSync('')),err(()=>owned.replaceSync()),err(()=>owned.replaceSync(Symbol())),owned.cssRules.length);
  sheet.replaceSync('@import "data:text/css,p%7B%7D"; i {height:9px}');
  row('가져오기',list.length,list[0].selectorText,err(()=>sheet.insertRule('@import "data:text/css,b%7B%7D";')),list.length);
  row('가져오기 위치',err(()=>sheet.insertRule('@import "data:text/css,b%7B%7D";',1)),err(()=>sheet.insertRule('@import "a";',4)));
  const x=new CSSStyleSheet({disabled:'false'});
  row('옵션',x.disabled,x.cssRules!==list,new CSSStyleSheet(null).disabled,err(()=>new CSSStyleSheet(1)));
  row('호출',err(()=>CSSStyleSheet()),err(()=>new StyleSheet()),err(()=>new CSSRuleList()));
  const order=[];
  sheet.replaceSync({toString(){order.push('호출');sheet.replaceSync('q{}');order.push(list[0].selectorText);return 'b{}';}});
  row('재진입',order,list[0].selectorText,list.length);
  const keep=list[0];
  row('변환 중단',err(()=>sheet.replaceSync({toString(){throw new RangeError();}})),keep===list[0]);
  const p=sheet.replace('section {width:31px}');
  row('비동기 교체',p instanceof Promise,list.length,list[0].selectorText,list[0].style.width,keep.parentStyleSheet===sheet);
  sheet.replaceSync(null);
  row('문서 보존',doc.length===n,doc[0]===owned,owned.cssRules[0].style.width,list.length);
  return rows;
}
