async function compareDom(change) {
  const box=document.getElementById('box');
  const sheet=new CSSStyleSheet(),list=document.adoptedStyleSheets,checks=[];
  async function observe(name,w,h,nw,nh) {
    let row;
    for(let i=0;i<60;i++){
      await new Promise(done=>setTimeout(done,24));
      try {
        const rect=box.getBoundingClientRect();
        row=[name,box.width,box.height,box.naturalWidth,box.naturalHeight,rect.x,rect.y,rect.width,rect.height,
          getComputedStyle(box).visibility,box.alt,document.getElementById('box')===box];
        if(row[1]===w&&row[2]===h&&row[3]===nw&&row[4]===nh)break;
      } catch(error) {
        if(error.name==='NotSupportedError'&&name==='숨김'&&box.naturalWidth===0&&box.naturalHeight===0){
          throw Error('숨김 상자와 원본 누락');
        }
        if(error.name!=='InvalidStateError')throw error;
      }
    }
    if(!row)throw Error(name+' 배치 대기');
    checks.push(row);
    if(!row[3]||!row[4])throw Error(name+' 원본 누락');
  }
  try {
    await observe('초기',72,48,24,16);
    sheet.replaceSync('#box { visibility: hidden; width: 36px; height: 24px }');
    list.push(sheet);
    await observe('숨김',36,24,24,16);
    sheet.replaceSync('#box { width: 0; height: 18px }');
    await observe('너비 없음',0,18,24,16);
    sheet.replaceSync('#box { width: 27px; height: 0 }');
    await observe('높이 없음',27,0,24,16);
    sheet.replaceSync('#box { width: 0; height: 0 }');
    await observe('빈 상자',0,0,24,16);
    sheet.replaceSync('#box { width: 0; height: 26px; padding: 3px; border: 8px solid red }');
    await observe('빈 내용',0,26,24,16);
    sheet.replaceSync('#box { visibility: hidden; width: 52px; height: 36px; padding: 3px; border: 8px solid blue; box-sizing: border-box }');
    await observe('숨긴 테두리',30,14,24,16);
    change(true);
    await observe('숨긴 채로 교체',30,14,10,10);
    sheet.cssRules[0].style.visibility='visible';
    await observe('다시 표시',30,14,10,10);
    sheet.replaceSync('#box { width: 0; height: 0 }');
    await observe('두 번째 빈 상자',0,0,10,10);
    change(false);
    await observe('빈 상태에서 복원',0,0,24,16);
    list.length=0;
    await observe('복원',72,48,24,16);
  }finally{list.length=0;change(false);}
  return {checks};
}
