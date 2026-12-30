async function compareDom(change) {
  const checks=[],box=document.getElementById('box'),sheets=document.styleSheets;
  const node=document.querySelector('style'),sheet=node.sheet,media=sheet.media;
  if(!media||typeof media.appendMedium!=='function')throw Error('요소 매체 누락');
  const n=sheets.length,source=node.textContent,attr=node.getAttribute('media');
  const original=media.mediaText,rule=Array.from(sheet.cssRules).find(r=>r.selectorText==='#box');
  const width=rule.style.width,base=new CSSStyleSheet(),adopted=document.adoptedStyleSheets;
  base.replaceSync('.start { width: 76px } .next { width: 48px }');
  async function size(label,expected) {
    let current;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{current=getComputedStyle(box).width;if(current===expected)break;}
      catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    checks.push([label,current,media.mediaText,node.getAttribute('media')===attr,
      node.sheet===sheet,sheet.media===media,sheet.disabled,node.textContent===source,sheets.length===n]);
  }
  try {
    adopted.push(base);
    await size('처음','128px');
    sheet.media='PRINT';
    await size('인쇄','76px');
    media.appendMedium('screen');
    await size('화면 추가','128px');
    media.deleteMedium('screen');
    await size('화면 삭제','76px');
    rule.style.width='82px';
    await size('인쇄 중 편집','76px');
    media.mediaText='(min-width: 10px)';
    await size('넓은 화면','82px');
    sheet.media='(max-width: 10px)';
    await size('좁은 화면','76px');
    media.mediaText='';
    await size('빈 조건','82px');
    sheet.disabled=true;
    media.mediaText='print';
    await size('비활성 중 변경','76px');
    sheet.disabled=false;
    await size('활성 뒤 인쇄','76px');
    media.appendMedium('screen');
    await size('화면 복원','82px');
    change(true);
    await size('클래스 변경','96px');
    sheet.media='???';
    await size('조건 오류','48px');
    sheet.media='all';
    await size('조건 복귀','96px');
    change(false);
    await size('클래스 복귀','82px');
    sheet.media='print';
    rule.style.width=width;
    await size('인쇄 중 복원','76px');
    sheet.media=null;
    await size('조건 비우기','128px');
  } finally {
    sheet.disabled=false;
    rule.style.width=width;
    sheet.media=original;
    adopted.pop();
    change(false);
  }
  await size('정리','128px');
  checks.push(['독립',base.media.mediaText,media===sheet.media,adopted.length,rule.style.width]);
  return {checks};
}
