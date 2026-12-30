async function compareDom(change) {
  const checks=[],row=(...values)=>checks.push(values);
  const el=document.querySelector('style'),sheet=el.sheet,list=sheet.cssRules;
  const box=document.getElementById('box'),source=el.textContent,n=list.length;
  if(!list[0].style)throw Error('규칙 선언 누락');
  sheet.insertRule('#box {width:91px}',n);
  const rule=list[n],d=rule.style;
  async function size(name,expected){
    let width;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{
        width=getComputedStyle(box).width;
        if(width===expected)break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(name,width,rule.style===d,el.sheet===sheet,el.textContent===source);
  }
  row('연결',rule.parentStyleSheet===sheet,d.parentRule===rule,d.cssText,rule.cssText);
  await size('추가','91px');
  d.width='82px';
  await size('속성 쓰기','82px');
  rule.selectorText='.other';
  row('선택자',rule.selectorText,rule.cssText,list[n]===rule);
  await size('대상 해제','128px');
  rule.selectorText=':not(';
  row('구문 거절',rule.selectorText,d.width);
  rule.selectorText=' #box , .other ';
  await size('대상 복원','82px');
  change(true);
  await size('클래스 변경','96px');
  d.setProperty('width','67px','IMPORTANT');
  row('중요도',d.getPropertyPriority('width'),rule.cssText);
  await size('우선 적용','67px');
  row('제거',d.removeProperty('width'),rule.cssText,d.length);
  await size('클래스 유지','96px');
  change(false);
  rule.style='width: 74px';
  await size('선언 대입','74px');
  d.cssText='width:44px; width:106px';
  await size('본문 대입','106px');
  sheet.deleteRule(n);
  d.width='5px';
  rule.selectorText='body';
  row('삭제 뒤',d.parentRule===rule,rule.parentStyleSheet,rule.cssText,list.length===n);
  await size('복원','128px');
  return {checks};
}
