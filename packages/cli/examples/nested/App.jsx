import {useState} from 'react';

export default function App() {
  const [phase,show] = useState(0);
  const [count,set] = useState(0);
  const [error,fail] = useState(false);
  function start() {
    if (phase) return;
    cancelAnimationFrame(requestAnimationFrame(()=>fail(true)));
    let since;
    function step(time) {
      since ??= time;
      const next=Math.min(4,1+Math.floor((time-since)/600));
      show(next);
      if(next<4)requestAnimationFrame(step);
    }
    requestAnimationFrame(step);
  }
  return <div>
    <button onClick={start}>교체 시작</button>
    <p>{error?'취소 오류':'진행 '+phase+' 호출 '+count}</p>
    <div className="progress" style={{'--progress':(40+phase*60)+'px'}} />
    <div key={phase===4?'new':'old'} className="list">
      <button className="first" onClick={()=>set(n=>n+1)}>처음</button>
      <div className="inside"/>
      <button className="last" onClick={()=>set(n=>n+10)}>끝</button>
    </div>
    <div className="outside"/>
    <p>문서 끝</p>
  </div>;
}
