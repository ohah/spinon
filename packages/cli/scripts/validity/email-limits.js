// 브라우저 번역과 무관한 스피논의 메시지와 문자열 한도다.
(()=>{
  function check(ok,label){if(!ok)throw Error(label);}
  function reject(fn,name){
    let caught;
    try{fn();}catch(e){caught=e.name;}
    check(caught===name,'거부 '+name+' '+caught);
  }
  const x=document.createElement('input');
  x.type='EmAiL';
  x.value='bad';
  const v=x.validity;
  check(v.typeMismatch&&x.validationMessage==='이메일 주소를 입력하세요.','형식');
  x.setCustomValidity('사용자 오류');
  check(x.validationMessage==='사용자 오류'&&v.customError&&v.typeMismatch,'우선순위');
  x.setCustomValidity('');
  reject(()=>x.setSelectionRange(0,1),'InvalidStateError');
  for(const name of ['pattern','minlength']){
    x.setAttribute(name,'2');
    reject(()=>x.checkValidity(),'NotSupportedError');
    reject(()=>v.typeMismatch,'NotSupportedError');
    check(!x.matches(':valid,:invalid'),'미지원');
    x.removeAttribute(name);
  }
  x.value={toString(){x.multiple=true;return ' a@b , c@d ';}};
  check(v.valid&&x.value==='a@b,c@d','값 변환 순서');
  const big='a'.repeat(1048570);
  x.value='  '+big+'@b , c@d ';
  reject(()=>{x.value=' '+big+'x@b , c@d ';},'QuotaExceededError');
  check(x.value.length===1048576&&v.valid&&x.selectionStart===null,'한도와 선택');
  x.value='a@b  , missing ';
  const bad=()=>{throw Error('공개 접근자 호출');};
  Object.defineProperties(x,{type:{get:bad},multiple:{get:bad},getAttribute:{value:bad}});
  check(x.validationMessage==='이메일 주소를 입력하세요.','종류 확인');
  x.value=' \na@b \r, c@d ';
  check(v.valid&&x.value==='a@b,c@d','속성 확인');
  const y=document.createElement('input');
  y.type='text';
  y.multiple=true;
  y.defaultValue=' a@b , c@d ';
  y.type='email';
  y.type='search';
  y.removeAttribute('multiple');
  y.removeAttribute('type');
  const copy=document.importNode(y,true);
  check(copy.value==='a@b,c@d'&&!copy.hasAttribute('multiple')&&!copy.hasAttribute('type'),'원문 복제');
  copy.defaultValue='  next  ';
  check(copy.value==='  next  '&&y.value==='a@b,c@d','기본값 독립');
})();
