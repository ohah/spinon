// Spinon 문구, 객체 수신자, 한도와 지원하지 않는 상태를 확인한다.
(()=>{
  const check=(ok,label)=>{if(!ok)throw Error(label);};
  function error(name,fn){
    try{fn();}catch(e){check(e.name===name,e.name);return;}
    throw Error('예외 누락 '+name);
  }
  const outer=document.createElement('fieldset');
  const descriptor=Object.getOwnPropertyDescriptor(HTMLFieldSetElement.prototype,'disabled');
  check(outer instanceof HTMLFieldSetElement&&outer instanceof HTMLElement,'입력 그룹');
  check(!outer.disabled&&descriptor.enumerable&&descriptor.configurable,'그룹 기본값');
  outer.disabled='false';
  check(outer.getAttribute('disabled')===''&&outer.disabled,'불리언 대입');
  const copy=outer.cloneNode(false);
  outer.disabled=0;
  check(!outer.hasAttribute('disabled')&&!outer.disabled&&copy.disabled,'복제와 제거');
  outer.setAttribute('disabled','false');
  check(outer.disabled&&outer.getAttribute('disabled')==='false','속성 존재');
  error('TypeError',()=>descriptor.get.call(document.createElement('div')));
  error('TypeError',()=>descriptor.set.call({},true));
  error('TypeError',()=>new HTMLFieldSetElement());
  const x=document.createElement('input');
  const v=x.validity;
  for(const name of ['rangeUnderflow','rangeOverflow','stepMismatch','badInput']){
    const d=Object.getOwnPropertyDescriptor(ValidityState.prototype,name);
    check(d.enumerable&&d.configurable&&!d.set,name);
    error('TypeError',()=>d.get.call({}));
    check(!v[name],name);
  }
  x.type='number';
  x.min='1';x.max='2';x.value='0';
  check(x.validationMessage==='최솟값 이상의 숫자를 입력하세요.','최솟값');
  x.value='3';
  check(x.validationMessage==='최댓값 이하의 숫자를 입력하세요.','최댓값');
  x.value='1.5';
  check(x.validationMessage==='허용한 간격에 맞는 숫자를 입력하세요.','간격');
  x.min='2';x.max='1';
  check(x.validationMessage==='허용 범위를 확인하세요.','범위 역전');
  x.required=true;x.value='invalid';
  check(v.valueMissing&&!v.badInput&&!v.rangeOverflow&&!v.rangeUnderflow&&!v.stepMismatch,'빈 값');
  check(x.matches(':in-range')&&x.matches(':invalid'),'필수');
  x.setCustomValidity('메시지');x.valueAsNumber=5;
  check(v.customError&&v.rangeOverflow&&x.validationMessage==='메시지','앱 오류');
  x.setCustomValidity('');
  x.min='0';x.max='5';x.step='1e-300';
  x.value='0'.repeat(1048575)+'5';
  check(v.valid&&x.matches(':in-range')&&x.valueAsNumber===5,'상한');
  error('QuotaExceededError',()=>{x.value=x.value+'0';});
  check(v.valid&&x.valueAsNumber===5,'거부 뒤 값');
  x.value='-1e99999999999999999999999';
  check(v.valueMissing,'오버플로');
  x.value='1e-99999999999999999999999';
  check(v.valid&&x.valueAsNumber===0,'언더플로');
  x.type='text';x.pattern='.+';
  error('NotSupportedError',()=>v.stepMismatch);
  x.type='date';
  error('NotSupportedError',()=>v.rangeUnderflow);
})();
