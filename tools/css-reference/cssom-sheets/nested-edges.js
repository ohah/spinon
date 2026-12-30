function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values),el=document.createElement('style');
  el.textContent='@namespace x url("urn:x"); @layer demo {} @container card (width > 50px){} @starting-style {} @scope (.outer) { .item {} }';
  document.head.appendChild(el);
  const sheet=el.sheet,list=sheet.cssRules,layer=list[1],container=list[2],start=list[3],scope=list[4];
  const err=f=>{try{f();return '성공';}catch(e){return [e.name,e.code??0];}};
  row('그룹 종류',container instanceof CSSContainerRule,container.conditionText,start instanceof CSSStartingStyleRule,
      scope instanceof CSSScopeRule,scope.cssRules[0].selectorText,layer.name);
  const parent=layer.cssRules[layer.insertRule('x|p { &.a {width:12px} }')],children=parent.cssRules;
  row('이름공간',parent.selectorText,children[0].selectorText,parent.parentRule===layer,children[0].parentStyleSheet===sheet);
  const other=children[parent.insertRule('x|b{}',1)];
  other.selectorText='y|bad';
  row('접두어',other.selectorText,err(()=>parent.insertRule('y|b {}')),children.length);
  other.selectorText='[title="&"]';
  row('문자열',other.selectorText,children[1]===other);
  const top=start.cssRules[start.insertRule('main {}')];
  top.style.height='12px';
  row('시작',top.selectorText,start.cssText,top.parentRule===start);
  const old=children[0],style=old.style;
  const order=[];
  parent.insertRule({toString(){order.push('본문');return '&.b {}';}},
      {valueOf(){order.push('번호');parent.deleteRule(0);return 1;}});
  row('변환',order,old.parentRule,style.parentRule===old,children[0]===other,children[1].selectorText);
  const g=container.cssRules[container.insertRule('p { > b { width:11px } }')],child=g.cssRules[0];
  child.style.width={toString(){container.deleteRule(0);return '39px';}};
  row('변환 중 부모 삭제',g.parentRule,child.parentRule===g,child.parentStyleSheet,g.cssText,container.cssRules.length);
  const replacement=parent.insertRule({toString(){el.textContent='b{}';return 'i{}';}});
  row('시트 교체',replacement,children[0].selectorText,sheet.ownerNode,parent.parentStyleSheet===sheet,el.sheet.cssRules[0].selectorText);
  el.remove();
  row('복원',document.styleSheets.length);
  return rows;
}
