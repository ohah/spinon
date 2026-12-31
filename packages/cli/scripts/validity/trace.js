// 처리기가 값을 바꾼 경우에도 이번 결과는 유지하고 다음 검사부터 변경을 반영한다.
function changeDuringInvalid(){
  const field=document.createElement('input');
  field.required=true;
  const live=field.validity;
  let count=0;
  field.addEventListener('invalid',e=>{
    if(e.isTrusted&&e.cancelable&&!e.bubbles&&e.target===field)count++;
    e.preventDefault();
    field.value='7';
  });
  return live.valueMissing&&!field.checkValidity()&&count===1&&live.valid&&
    field.checkValidity()&&live===field.validity&&count===1;
}

let first,live;
export function observe(value){
  const x=document.getElementById('field');
  if(!first){
    if(!changeDuringInvalid())return 'change';
    first=x;
    live=x.validity;
  }
  if(first!==x||live!==x.validity||!(live instanceof ValidityState)||x.value!==value)return 'field';
  const flags=[x.willValidate,live.valueMissing,live.valid];
  for(const selector of ['input:valid','input:invalid']){
    const on=x.matches(selector);
    const result=on?x:null;
    const list=document.querySelectorAll(selector);
    if(x.closest(selector)!==result||document.querySelector(selector)!==result||
        list.length!==Number(on)||(on&&list[0]!==x)||
        document.querySelector(selector+' ~ .mark')!==(on?document.querySelector('.mark'):null))return 'query';
    flags.push(on);
  }
  let order='';
  const parent=x.parentNode;
  function record(e){
    if(!e.isTrusted||!e.cancelable||e.bubbles||e.composed||e.target!==x)order+='!';
    if(e.currentTarget===parent)order+=e.eventPhase===1?'C':'B';
    else{
      order+=e.eventPhase===2?'T':'?';
      e.preventDefault();
      if(!e.defaultPrevented)order+='!';
    }
  }
  parent.addEventListener('invalid',record,true);
  parent.addEventListener('invalid',record);
  x.addEventListener('invalid',record);
  try{flags.push(x.checkValidity());}
  finally{
    x.removeEventListener('invalid',record);
    parent.removeEventListener('invalid',record,true);
    parent.removeEventListener('invalid',record);
  }
  return flags.map(Number).join('')+(order||'-');
}
export function props(step){
  return {required:step>=1&&step<=6,locked:step===4,disabled:step===5};
}
