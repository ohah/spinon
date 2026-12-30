function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const probe=fn=>{try{return fn()}catch(e){return e.name}};
  const sheet=new CSSStyleSheet(),rules=sheet.cssRules;
  sheet.replaceSync('@container card (width > 10px) { .child {} } @scope (.outer) to (.bottom) { .item {} }');
  const item=rules[0],scope=rules[1];
  const supported=!!(item?.conditions&&'containerName' in item&&'containerQuery' in item&&'start' in scope&&'end' in scope);
  row('세부 조회 제공',supported);
  if(!supported)return rows;
  const list=item.conditions,first=list[0];
  row('단일',item.conditionText,item.containerName,item.containerQuery,first.name,first.query);
  row('목록',item.conditions===list,Array.isArray(list),Object.isFrozen(list),list.length,
      Object.keys(first),Object.isFrozen(first),Object.getPrototypeOf(first)===Object.prototype);
  row('목록 쓰기',Reflect.set(list,0,{}),Reflect.deleteProperty(list,0),probe(()=>list.push({})));
  first.name='edited';first.query='(height < 1px)';
  row('항목 쓰기',item.conditions[0]===first,first.name,first.query,item.containerName,
      item.containerQuery,item.conditionText,list.length);
  row('경계',scope.start,scope.end,scope.cssRules[0].selectorText,scope.cssRules[0].parentRule===scope);
  const keys=[[CSSContainerRule,item,'containerName'],[CSSContainerRule,item,'containerQuery'],
    [CSSContainerRule,item,'conditions'],[CSSScopeRule,scope,'start'],[CSSScopeRule,scope,'end'],
    [CSSConditionRule,item,'conditionText']];
  for(const [type,r,key] of keys) {
    const d=Object.getOwnPropertyDescriptor(type.prototype,key);
    row(key,d.enumerable,d.configurable,typeof d.get,typeof d.set,
      probe(()=>d.get.call({})),Reflect.set(r,key,'bad'),probe(()=>{'use strict';r[key]='bad';return '성공'}));
  }
  const nested=scope.cssRules[0];
  nested.style.width='82px';
  row('자식 변경',scope.start,scope.end,scope===rules[1],nested===scope.cssRules[0],nested.style.width);
  sheet.deleteRule(0);
  row('제거',item.parentStyleSheet,item.conditions===list,item.containerName,item.conditionText,item.conditions[0].name);
  for(const [key,text] of [
      ['이름 생략','(width < 2px)'],['이름','root (min-width: 20px) and (max-height: 100px)'],
      ['이스케이프','c\\)ard (min-width: 1px)'],['여러 조건','a (width > 50px), b (height > 200px)'],
      ['스타일','root style(--main: red)']]) {
    sheet.replaceSync('@container '+text+' {p{}}');
    const c=rules[0];
    row(key,c?.conditionText,c?.containerName,c?.containerQuery,c?.conditions.map(v=>[v.name,v.query]));
  }
  for(const [key,text] of [['생략',''],['끝','to (.last)'],['시작','(.a, .b)'],
      ['양쪽','(:is(.a,.b)) to (.last,.divider)'],['괄호','([title=") to ("]) to (.end)']]) {
    sheet.replaceSync('@scope '+text+' { .child {} }');
    row(key,rules[0]?.start,rules[0]?.end);
  }
  row('이전 경계',scope.start,scope.end,scope.parentStyleSheet,nested.parentRule===scope);
  sheet.replaceSync('@supports (display: grid) { @container inner (width > 10px) {p{}} } @media print {}');
  for(const [key,r] of [['지원',rules[0]],['중첩',rules[0].cssRules[0]],['매체',rules[1]]]){
    const saved=r.conditionText;
    row(key,saved,Reflect.set(r,'conditionText','all'),r.conditionText===saved,probe(()=>{'use strict';r.conditionText='screen';return '성공'}));
  }
  const inner=rules[0].cssRules[0];
  row('중첩 이름',inner.containerName,inner.containerQuery,inner.conditions[0].name,inner.parentRule===rules[0]);
  return rows;
}
