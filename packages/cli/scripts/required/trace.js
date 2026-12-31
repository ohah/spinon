// 다음 화면으로 바꾸기 직전에 현재 문서의 각 조회 경로를 대조한다.
let first;
export function observe(){
  const x=document.getElementById('field');
  if(!first)first=x;
  const checks=[':required',':optional','[required]'];
  const flags=checks.map(q=>x.matches(q));
  if(first!==x||flags[0]===flags[1]||flags[0]!==flags[2]||flags[0]!==x.required||
     x.getAttribute('required')!==(flags[0]?'':null))return 'bad';
  for(let i=0;i<checks.length;i++){
    const selector='input'+checks[i];
    const result=flags[i]?x:null;
    const list=document.querySelectorAll(selector);
    if(x.closest(selector)!==result||document.querySelector(selector)!==result||
        list.length!==Number(flags[i])||(result&&list[0]!==result)||
        document.querySelector(selector+' ~ .mark')!==(result?document.querySelector('.mark'):null))return 'bad';
  }
  return flags.map(Number).join('');
}

export function props(step){
  return {required:step>=1&&step<=3,locked:step===2,disabled:step===3};
}
