function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const n=document.styleSheets.length,owned=document.styleSheets[0],l=document.adoptedStyleSheets;
  const a=new CSSStyleSheet(),b=new CSSStyleSheet(),c=new CSSStyleSheet();
  const label=x=>x===a?'a':x===b?'b':x===c?'c':'?';
  const state=()=>Array.from(l,label).join('');
  function op(name,run) {
    let result;
    try{result=run();}catch(e){result=[e.name,e.code??0];}
    row(name,result,state(),l===document.adoptedStyleSheets);
  }
  row('목록',Array.isArray(l),l instanceof Array,l.length,Object.isExtensible(l),Object.getPrototypeOf(l)===Array.prototype);
  op('대입',()=>{document.adoptedStyleSheets=[a,b,a];});
  row('별도 목록',document.styleSheets.length===n,Array.from(document.styleSheets).includes(a),
    Object.keys(l).join(','),Object.getOwnPropertyDescriptor(l,'0').writable);
  op('중간 삭제',()=>Reflect.deleteProperty(l,'1'));
  op('끝 삭제',()=>Reflect.deleteProperty(l,'2'));
  op('범위 밖 삭제',()=>Reflect.deleteProperty(l,'15'));
  op('길이 늘림',()=>Reflect.set(l,'length',99));
  op('건너뜀',()=>Reflect.set(l,'5',a));
  op('끝 교체',()=>Reflect.set(l,'1',c));
  op('추가',()=>l.push(b));
  op('앞에 삽입',()=>l.unshift(a));
  op('중간 교체',()=>l.splice(1,2,b,c,a).map(label).join(''));
  op('앞에서 빼기',()=>label(l.shift()));
  op('역순',()=>l.reverse()===l);
  op('번호로 교체',()=>Reflect.defineProperty(l,'0',{value:a}));
  op('쓰기 금지',()=>Reflect.defineProperty(l,'0',{value:c,writable:false}));
  op('잘못된 원소',()=>Reflect.set(l,'0',null));
  op('기존 시트',()=>Reflect.set(l,'0',owned));
  op('길이 줄임',()=>Reflect.set(l,'length','1'));
  op('길이 오류',()=>Reflect.set(l,'length',1.5));
  op('반복',()=>{document.adoptedStyleSheets=new Set([a,c,b]);});
  op('반복 아님',()=>{document.adoptedStyleSheets={0:a,length:1};});
  op('변환 실패',()=>{document.adoptedStyleSheets=[b,undefined];});
  op('적용 실패',()=>{document.adoptedStyleSheets=[c,owned];});
  document.adoptedStyleSheets=[a,b];
  op('자기 대입',()=>{document.adoptedStyleSheets=l;});
  op('마지막 제거',()=>label(l.pop()));
  op('확장 금지',()=>Reflect.preventExtensions(l));
  op('비우기',()=>{document.adoptedStyleSheets=[];});
  return rows;
}

// 모바일 문서의 한도만 검사한다. Chrome의 28행과 구별해 문서 세션에서 추가로 실행한다.
function checkSheetLimits(){
  const assert=(value,name)=>{if(!value)throw Error('시트 한도 '+name);};
  const quota=fn=>{
    try{fn();}
    catch(e){if(e.name==='QuotaExceededError')return;throw e;}
    throw Error('시트 한도 미적용');
  };
  const x=new CSSStyleSheet(),y=new CSSStyleSheet({disabled:true});
  const list=document.adoptedStyleSheets;
  const css='p{--wide:'+'x'.repeat(9000)+'}';
  x.replaceSync('b{width:81px}');
  y.replaceSync(css);
  const old=x.cssRules[0],style=old.style;
  try {
    document.adoptedStyleSheets=Array(128).fill(x);
    quota(()=>x.replaceSync(css));
    assert(x.cssRules[0]===old&&old.parentStyleSheet===x&&old.style===style,'규칙 참조');
    quota(()=>{style.cssText=css.slice(2,-1);});
    assert(style.width==='81px'&&style.length===1,'선언');
    quota(()=>{x.media='v'.repeat(9000);});
    assert(x.media.length===0,'조건');
    quota(()=>{document.adoptedStyleSheets=Array(128).fill(newSheet(css));});
    assert(list.length===128&&list.every(item=>item===x),'배열');
    document.adoptedStyleSheets=Array(128).fill(y);
    quota(()=>{y.disabled=false;});
    assert(y.disabled&&list.every(item=>item===y),'비활성');
    quota(()=>x.replaceSync(' '.repeat(1048577)));
    assert(x.cssRules[0]===old,'긴 입력');
  } finally {document.adoptedStyleSheets=[];}
  function newSheet(text){const sheet=new CSSStyleSheet();sheet.replaceSync(text);return sheet;}
}
