// 마지막 단계에서만 앞선 입력 중의 조회와 각 단계의 조회를 화면에 쓴다.
let history='',first;
export function observe(){
  const field=document.getElementById('field');
  let result='';
  for(const [selector,letter] of [[':read-write','W'],[':read-only','R'],[':placeholder-shown','H']]){
    const list=document.querySelectorAll('input'+selector);
    const hit=field.matches(selector);
    if(list.length!==Number(hit)||(hit&&list[0]!==field)||
        field.parentNode.querySelector('input'+selector)!==(hit?field:null)||
        field.closest('input'+selector)!==(hit?field:null))result+='!';
    if(hit)result+=letter;
    if(!first)first=list;
  }
  if(!field.matches(':placeholder-shown'))result+='-';
  if(!field.parentNode.matches(':read-only')||field.matches(':enabled')===field.matches(':disabled'))result+='!';
  if(first.length!==1||first[0]!==field)result+='!';
  history+=result;
  return history;
}
export function props(step,value){
  return {value:step===0?value:step===3?'B':'',disabled:step===2||step===3,
    locked:step===1||step===3,hint:step===4?undefined:'Hint'};
}
