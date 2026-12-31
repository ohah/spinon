// 선택 가능한 입력의 경계값과 복제 중 직접 만든 접근자에 대한 독립성을 확인한다.
(()=>{
  function check(ok,label){if(!ok)throw Error(label);}
  function reject(fn){
    try{fn();}catch(error){if(error.name==='QuotaExceededError')return;throw error;}
    throw Error('한도 검사 누락');
  }
  const big='가'.repeat(1048576);
  const x=document.createElement('input');
  x.type='url';
  x.value=' \t'+big+' \f';
  x.setSelectionRange(1,7,'backward');
  reject(()=>x.setRangeText('z',0,0));
  reject(()=>{x.value=' '+big+'! ';});
  check(x.value===big&&x.selectionStart===1&&x.selectionEnd===7&&
    x.selectionDirection==='backward','거부된 URL의 선택');
  x.type='password';
  reject(()=>{x.value=' '+big;});
  check(x.value===big&&x.selectionStart===1,'비밀번호 입력으로 전환한 뒤 한도');
  x.type='url';
  x.value='  ';
  x.type='search';
  x.defaultValue='초기값';
  const bad=()=>{throw Error('공개 접근자 호출');};
  const y=document.createElement('input');
  y.defaultValue=' abc ';
  y.type='url';
  y.removeAttribute('type');
  for(const field of [x,y]){
    Object.defineProperties(field,{type:{get:bad},getAttribute:{value:bad},value:{get:bad}});
  }
  const dirty=document.importNode(x,true);
  check(dirty.value===''&&dirty.defaultValue==='초기값','빈 값 복제');
  const clean=y.cloneNode(false);
  check(!clean.hasAttribute('type')&&clean.value==='abc'&&clean.defaultValue===' abc ','종류 없는 복제본');
  clean.defaultValue=' 다음 ';
  check(clean.value===' 다음 ','복제 이후 초기값');
})();
