export const dataMarkup='<main id="app"><div class="page"><div id="box" data-user-id="start"></div><div id="hidden"></div><div id="empty"></div></div></main>';
export const changeData='next=>{const box=document.getElementById("box");box.dataset.userId=next?"next":"start";if(next)box.dataset.active="";else delete box.dataset.active;}';
export function dataTemplate(source){
  const before='<div id="box" className={next?\'next\':\'start\'}>';
  if(!source.includes(before))throw Error('사용자 데이터를 비교할 상자가 없습니다');
  return source.replace(before,'<div id="box" data-user-id={next?"next":"start"} data-active={next?"":undefined}>');
}
