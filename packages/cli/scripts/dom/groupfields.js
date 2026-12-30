async function compareDom(change) {
  const checks=[],row=(...v)=>checks.push(v);
  const box=document.getElementById('box'),sheet=new CSSStyleSheet(),adopted=document.adoptedStyleSheets;
  sheet.replaceSync('.page { container-type: inline-size; container-name: panel; width: 230px } @container panel (min-width: 200px) { #box { width: 76px } #box.next {width: 50px} }');
  const [page,group]=sheet.cssRules;
  if(!group?.conditions||!('containerName' in group))throw Error('그룹 세부 조회 누락');
  const list=group.conditions,item=list[0],rule=group.cssRules[0];
  row('조건',group.conditionText,group.containerName,group.containerQuery,item.name,item.query,Object.isFrozen(list));
  row('쓰기',Reflect.set(group,'conditionText','print'),Reflect.set(group,'containerName','other'),
      Reflect.set(group,'conditions',[]),Reflect.set(list,0,{}));
  const scopeSheet=new CSSStyleSheet();
  scopeSheet.replaceSync('@scope (.page) to (.stop) { #box {width: 9px} }');
  const scope=scopeSheet.cssRules[0],child=scope.cssRules[0];
  row('범위',scope.start,scope.end,child.parentRule===scope,child.selectorText);
  child.style.width='17px';
  row('범위 자식',scope.start,scope.end,child.style.width,Reflect.set(scope,'end','div'));
  scopeSheet.deleteRule(0);
  row('이전 범위',scope.start,scope.end,scope.parentStyleSheet,child.parentRule===scope);
  async function size(label,expected) {
    let width;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{width=getComputedStyle(box).width;if(width===expected)break;}
      catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(label,width,group.conditions===list,item===list[0],group.containerName,group.containerQuery);
  }
  try {
    await size('연결 전','128px');
    adopted.push(sheet);
    await size('연결','76px');
    item.name='other';
    item.query='(max-width: 1px)';
    row('기록 편집',list[0].name,list[0].query,group.conditionText,group.cssRules[0]===rule);
    rule.style.width='63px';
    await size('선언 편집','63px');
    page.style.width='180px';
    await size('축소','128px');
    page.style.width='220px';
    await size('확대','63px');
    change(true);
    await size('클래스 변경','50px');
    change(false);
    await size('복원','63px');
    sheet.deleteRule(1);
    await size('삭제','128px');
    row('이전 컨테이너',group.parentStyleSheet,group.conditions[0].name,rule.parentRule===group);
  } finally {adopted.length=0;change(false);}
  row('정리',adopted.length,scopeSheet.cssRules.length);
  return {checks};
}
