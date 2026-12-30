function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const probe=fn=>{try{return fn()}catch(e){return e.name}};
  const sheet=new CSSStyleSheet(),rules=sheet.cssRules;
  sheet.insertRule('@media screen {}');
  const group=rules[0];
  group.insertRule('@scope to (.stop) { @container c\\)ard (width > 50px), (height < 3px) {p{}} }');
  const scope=group.cssRules[0],inner=scope.cssRules[0],list=inner.conditions;
  row('삽입',scope.start,scope.end,inner.containerName,inner.containerQuery,list.map(i=>[i.name,i.query]));
  row('객체',scope.parentRule===group,inner.parentRule===scope,inner.parentStyleSheet===sheet,list!==inner.conditions.slice());
  for(const [type,k,receiver] of [[CSSScopeRule,'end',inner],[CSSContainerRule,'conditions',scope],
      [CSSContainerRule,'containerName',group],[CSSConditionRule,'conditionText',scope]]) {
    row(k,probe(()=>Object.getOwnPropertyDescriptor(type.prototype,k).get.call(receiver)));
  }
  list[0].name='zzz';
  row('실패',probe(()=>group.insertRule('@scope (.a) to {}')),probe(()=>group.insertRule('@container x (width > 50px), {}')),
      group.cssRules.length,group.cssRules[0]===scope,list===inner.conditions,inner.conditionText);
  group.deleteRule(0);
  row('분리',scope.parentRule,scope.end,inner.parentRule===scope,inner.parentStyleSheet,inner.conditions[0].name);
  for(const [key,css] of [['조건 생략','named'],['식별자','\\31 23 (width > 1px)'],['한글','영역 (width > 2px)']]) {
    sheet.replaceSync('@container '+css+' {p{}}');
    const r=rules[0];
    row(key,r?.conditionText,r?.containerName,r?.containerQuery,r?.conditions.map(c=>[c.name,c.query]));
  }
  return rows;
}
