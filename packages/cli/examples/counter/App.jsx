import {useState} from 'react';

// 브라우저와 모바일이 같은 문서를 읽었는지 변경 전에 확인한다.
function current(count) {
  const root=document.body.firstChild;
  const card=root.firstChild;
  const row=card.firstChild.nextSibling;
  const score=row.firstChild;
  const button=score.nextSibling;
  return root.localName==='main' && root.id==='app' &&
    root.firstChild===card && card.parentNode===root &&
    card.className==='card' && row.getAttribute('class')==='row' &&
    score.localName==='p' && score.textContent==='횟수 '+count &&
    button.localName==='button' && button.parentNode===row && button.nextSibling===null &&
    button.firstChild.nodeType===3 && button.textContent==='추가';
}

export default function App(){
  const [count,setCount]=useState(0);
  const done=count===2;
  function add(){
    try {setCount(current(count)?count+1:-1);}
    catch {setCount(-1);}
  }
  return <div className="card">
    <p className="title">내 카운터</p>
    <div className="row">
      <p className="score">{count<0?'조회 실패':'횟수 '+count}</p>
      <button className={done?'done':count===1?'active':'ready'}
        disabled={done} onClick={add}>{done?'완료':'추가'}</button>
    </div>
  </div>;
}
