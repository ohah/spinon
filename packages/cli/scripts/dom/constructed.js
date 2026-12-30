async function compareDom(change) {
  const checks=[],row=(...values)=>checks.push(values);
  const el=document.querySelector('style'),owned=el.sheet,box=document.getElementById('box');
  const sheets=document.styleSheets,n=sheets.length;
  let sheet;
  try{sheet=new CSSStyleSheet({disabled:true});}catch{}
  if(!sheet||typeof sheet.replace!=='function')throw Error('생성 시트 누락');
  const list=sheet.cssRules;
  row('생성',sheet.ownerNode,sheet.ownerRule,sheet.title,sheet.href,sheet.disabled,list.length,sheets.length===n);
  sheet.replaceSync('#box { width: 67px; &.start { width: 45px } }');
  const root=list[0],child=root.cssRules[0];
  row('선언',root.parentStyleSheet===sheet,root.style.width,child.style.width,child.parentRule===root);
  sheet.disabled=false;
  child.style.width='50px';
  row('자식',child.style.width,sheet.disabled,list===sheet.cssRules,root.cssRules[0]===child);
  const order=[];
  const p=sheet.replace({toString(){order.push('변환');return '#box {width: 29px}';}});
  order.push('반환');
  p.then(value=>order.push(value===sheet?'해결':'다른 시트'));
  row('즉시',p instanceof Promise,list===sheet.cssRules,list.length,list[0].style.width,order.join(' '));
  row('해결',await p===sheet,order.join(' '),root.parentStyleSheet,child.parentRule===root,child.parentStyleSheet);
  const current=list[0];
  root.style.width='20px';
  row('이전 규칙',root.style.width,current.style.width,root!==current,current.parentStyleSheet===sheet);
  async function refusal(name,operation) {
    let result;
    try{result=operation();}catch(e){row(name,'호출',e.name);return;}
    try{await result;row(name,'성공');}
    catch(e){row(name,result instanceof Promise?'거부':'반환',e.name);}
  }
  await refusal('요소 시트',()=>owned.replace(''));
  await refusal('인수 누락',()=>sheet.replace());
  await refusal('기호',()=>sheet.replace(Symbol()));
  await refusal('수신자',()=>sheet.replace.call({},''));
  await refusal('변환 중단',()=>sheet.replace({toString(){throw new RangeError();}}));
  row('거부 뒤',list[0]===current,list.length,current.parentStyleSheet===sheet,el.sheet===owned);
  const a=sheet.replace('a{}'),old=list[0],b=sheet.replace('b{}');
  row('연속',a!==b,old.selectorText,list[0].selectorText,await a===sheet,await b===sheet,old.parentStyleSheet);
  const adopted=document.adoptedStyleSheets,original=el.textContent;
  async function size(name,expected){
    let width;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{width=getComputedStyle(box).width;if(width===expected)break;}
      catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(name,width,adopted.length,document.adoptedStyleSheets===adopted,el.textContent===original,sheets.length===n);
  }
  try {
    sheet.replaceSync('#box{width:88px}');
    await size('연결 전','128px');
    document.adoptedStyleSheets=[sheet];
    await size('연결','88px');
    const other=new CSSStyleSheet();
    other.insertRule('#box{width:61px}');
    adopted.push(other);
    await size('뒤에 추가','61px');
    adopted.reverse();
    await size('역순','88px');
    adopted.push(other);
    await size('중복','61px');
    other.disabled=true;
    await size('중복 정지','88px');
    list[0].style.width='81px';
    await size('선언 변경','81px');
    const detached=list[0];
    await sheet.replace('#box {width:77px; &.next{width:71px}}');
    detached.style.width='44px';
    await size('비동기 복원','77px');
    change(true);
    await size('클래스 변경','71px');
    list[0].cssRules[0].style.width='64px';
    await size('중첩 수정','64px');
    change(false);
    await size('클래스 복귀','77px');
    other.disabled=false;
    adopted.pop();
    await size('중복 해제','77px');
    adopted.splice(1,1);
    await size('가운데 제거','61px');
    adopted.length=0;
    await size('전체 해제','128px');
    const media=new CSSStyleSheet({media:'print'});
    media.replaceSync('#box {width:54px}');
    adopted.push(media);
    await size('인쇄','128px');
    media.media.mediaText='screen';
    await size('화면','54px');
    media.replaceSync('');
    await size('빈 시트','128px');
  } finally {document.adoptedStyleSheets=[];}
  row('분리',sheet.ownerNode,adopted.length,owned===el.sheet,sheet.cssRules===list,adopted===document.adoptedStyleSheets);
  return {checks};
}
