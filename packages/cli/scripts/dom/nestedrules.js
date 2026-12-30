async function compareDom(change) {
  const checks=[],row=(...values)=>checks.push(values);
  const el=document.querySelector('style'),sheet=el.sheet,list=sheet.cssRules;
  const box=document.getElementById('box'),source=el.textContent,n=list.length;
  if(!list[0].cssRules)throw Error('중첩 규칙 누락');
  const root=list[sheet.insertRule('#box { width: 90px; }',n)],rules=root.cssRules;
  async function size(name,expected){
    let width;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try {
        width=getComputedStyle(box).width;
        if(width===expected)break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(name,width,rules===root.cssRules,el.sheet===sheet,el.textContent===source);
  }
  await size('부모','90px');
  const child=rules[root.insertRule('&.start { width: 78px }')],style=child.style;
  row('연결',child.parentRule===root,child.parentStyleSheet===sheet,style.parentRule===child,child.selectorText);
  await size('자식','78px');
  style.width='73px';
  await size('선언','73px');
  child.selectorText='&.next';
  await size('대상 해제','90px');
  change(true);
  await size('클래스 변경','73px');
  const group=rules[root.insertRule('@media all {}',rules.length)];
  const leaf=group.cssRules[group.insertRule('&.next { width: 57px }')];
  row('그룹',group.parentRule===root,leaf.parentRule===group,leaf.parentStyleSheet===sheet,root.style.width,style.width);
  await size('두 단계','57px');
  leaf.style.width='62px';
  await size('손자 변경','62px');
  group.deleteRule(0);
  row('그룹 삭제',leaf.parentRule,leaf.parentStyleSheet,group.cssRules.length,child.style===style);
  await size('손자 제거','73px');
  change(false);
  await size('복귀','90px');
  root.selectorText='.other';
  await size('부모 교체','128px');
  root.selectorText='#box';
  child.selectorText='&.start';
  await size('부모 복귀','73px');
  root.deleteRule(0);
  style.width='41px';
  await size('분리 뒤','90px');
  sheet.deleteRule(n);
  row('삭제',root.parentStyleSheet,group.parentRule===root,group.parentStyleSheet,child.parentRule,list.length===n);
  await size('복원','128px');
  return {checks};
}
