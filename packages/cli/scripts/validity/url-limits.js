// 번역된 기본 메시지와 지원하지 않는 조건은 Spinon 내부 계약으로 대조한다.
(()=>{
  function check(value,label){if(!value)throw Error(label);}
  const input=document.createElement('input');
  const state=input.validity;
  input.type='url';
  input.required=true;
  input.value='bad';
  check(state.typeMismatch&&input.validationMessage==='URL을 입력하세요.','형식 안내');
  input.setCustomValidity('사용자 오류');
  check(state.typeMismatch&&state.customError&&input.validationMessage==='사용자 오류','우선순위');
  input.readOnly=true;
  check(state.typeMismatch&&!state.valid&&input.checkValidity()&&!input.validationMessage,'검사 제외');
  input.readOnly=false;
  for(const attr of ['pattern','minlength']){
    input.setAttribute(attr,'2');
    for(const read of [()=>state.typeMismatch,()=>state.valid,()=>input.validationMessage,
      ()=>input.checkValidity()]){
      let error;
      try{read();}catch(e){error=e.name;}
      check(error==='NotSupportedError',attr);
    }
    check(!input.matches(':valid,:invalid'),'선택 제외');
    input.removeAttribute(attr);
  }
  check(state.typeMismatch&&input.validationMessage==='사용자 오류','복구');
  input.setCustomValidity('');
  input.value=' ';
  check(!state.typeMismatch&&state.valueMissing&&input.validationMessage==='이 입력란을 작성하세요.','누락');
  input.value='http://a b/';
  check(state.valid&&input.value==='http://a b/'&&!input.validationMessage,'입력 보존');
})();
