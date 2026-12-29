// 같은 위치의 폼 요소를 재사용하면서 name만 바꾼다. 숨긴 요소도 검색 대상이다.
export const namesMarkup='<main id="app"><div class="page"><div id="first"><input id="a" name="first"><div><input id="b" name="First"><input id="c" name="first"></div><input id="space" name=" 한 글 "><input id="empty" name=""><input id="missing"><input id="reserved" name="item"></div><button id="last" name="first">검사</button></div></main>';

export const changeNames=`next=>{
  for(const [id,name] of [['a',next?'second':'first'],['b',next?'first':'First'],
      ['c',next?null:'first'],['last',next?'':'first']]){
    const el=document.getElementById(id);
    if(name===null)el.removeAttribute('name');
    else el.setAttribute('name',name);
  }
}`;

export function namesTemplate(source){
  const before='    <div id="hidden"></div><div id="empty"></div>';
  const button='<button onClick={start}>';
  if(!source.includes(before)||!source.includes(button))throw Error('이름을 대조할 요소가 없습니다');
  return source.replace(before,`    <div id="first">
      <input id="a" name={next?'second':'first'}/>
      <div><input id="b" name={next?'first':'First'}/><input id="c" name={next?null:'first'}/></div>
      <input id="space" name=" 한 글 "/><input id="empty" name=""/>
      <input id="missing"/><input id="reserved" name="item"/>
    </div>`).replace(button,'<button id="last" name={next?\'\':\'first\'} onClick={start}>');
}
