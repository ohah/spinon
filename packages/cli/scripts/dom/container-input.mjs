// 브라우저 기준과 실제 React 앱에 같은 중첩 순서를 넣는다.
export const isContainerInput=kind=>kind==='containers'||kind==='containerbox'||kind==='containerflow'||kind==='containerauto';
const children='<div id="inner"><div id="one"></div><div id="two"></div><div id="three"></div><div id="four"></div></div>';
export const containerMarkup='<main id="app"><div class="page"><div id="box" class="start">'+children+'</div></div></main>';
export function containerTemplate(source) {
  const pattern='<div id="box" className={next?\'next\':\'start\'}>';
  if(!source.includes(pattern+'</div>'))throw Error('비교할 상자가 없습니다');
  return source.replace(pattern,pattern+children);
}
