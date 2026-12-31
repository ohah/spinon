// Spinon의 문서 한도와 미지원 조건은 별도로 확인한다.
(()=>{
  function check(value,label){if(!value)throw Error(label);}
  function rejects(name,fn){
    try{fn();}catch(error){if(error.name===name)return;throw error;}
    throw Error('예외 누락 '+name);
  }
  const x=document.createElement('input');
  const state=x.validity;
  const text='가'.repeat(1048575)+'끝';
  x.setCustomValidity(text);
  check(x.validationMessage===text&&state.customError&&!state.valid,'경계');
  rejects('QuotaExceededError',()=>x.setCustomValidity(text+'!'));
  check(x.validationMessage===text,'실패 뒤 보존');
  x.setCustomValidity('');
  x.required=true;
  check(x.validationMessage==='이 입력란을 작성하세요.'&&!state.customError,'필수 안내');
  x.setAttribute('pattern','[a-z]+');
  x.setCustomValidity('앱 오류');
  rejects('NotSupportedError',()=>x.validationMessage);
  rejects('NotSupportedError',()=>state.valid);
  rejects('NotSupportedError',()=>x.checkValidity());
  x.removeAttribute('pattern');
  check(state.customError&&state.valueMissing&&x.validationMessage==='앱 오류','조건 복구');
  x.setCustomValidity('');
  x.value='가';
  check(state.valid&&x.checkValidity()&&x.validationMessage==='','해제');
})();
