async function compareDom(change) {
  const checks=[],row=(...values)=>checks.push(values);
  const el=document.querySelector('style');
  const sheet=el.sheet,list=sheet.cssRules;
  if(typeof sheet.insertRule!=='function'||typeof sheet.deleteRule!=='function')throw Error('규칙 편집 누락');
  const box=document.getElementById('box'),source=el.textContent;
  const first=list[0],n=list.length;
  const error=fn=>{try{fn();return null;}catch(e){return [e.name,e.code];}};
  async function size(name,expected){
    let width;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{
        width=getComputedStyle(box).width;
        if(width===expected)break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(name,width,el.sheet===sheet,list===sheet.cssRules,el.textContent===source);
  }
  await size('처음','128px');
  const index=sheet.insertRule('#box { width: 93px }',n);
  const added=list[n];
  row('추가',index===n,list.length===n+1,added.parentStyleSheet===sheet,
      added.selectorText,added.cssText,first===list[0],sheet===el.sheet);
  await size('추가 뒤','93px');
  row('중간',sheet.insertRule('#box { width: 87px }',n)===n,list[n+1]===added);
  const middle=list[n];
  await size('같은 우선순위','93px');
  row('기본 번호',sheet.insertRule('#box {width:78px}'),list[1]===first,list[n+1]===middle);
  const front=list[0];
  row('앞 삭제',sheet.deleteRule(0)===undefined,front.parentStyleSheet,front.cssText,list[0]===first);
  row('예외',error(()=>sheet.insertRule('p{} b{}')),error(()=>sheet.insertRule('?',-1)),
      error(()=>sheet.deleteRule(list.length)),error(()=>sheet.insertRule('not css')));
  row('거절 뒤',list.length===n+2,list[n]===middle,list[n+1]===added,sheet===el.sheet);
  sheet.deleteRule(n+1);
  row('뒤 삭제',added.parentStyleSheet,added.cssText,list.item(n+1),list[n]===middle);
  await size('삭제 뒤','87px');
  change(true);
  await size('클래스 변경','96px');
  change(false);
  await size('클래스 복원','87px');
  sheet.deleteRule(n);
  row('복원',list.length===n,list[0]===first,middle.parentStyleSheet,sheet.rules===list);
  await size('마지막','128px');
  return {checks};
}
