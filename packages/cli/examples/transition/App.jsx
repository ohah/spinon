import {useRef,useState} from 'react';

const names=['fade','tint','slide','grow','turn','late'];

// 모바일은 바꾼 문서를 아직 그리지 않았으면 InvalidStateError를 던진다. 다음 프레임에 다시 읽는다.
function readOpacity(element) {
  try { return Number(getComputedStyle(element).opacity); }
  catch(error) {
    if(error.name!=='InvalidStateError')throw error;
    return null;
  }
}

export default function App() {
  const [held,hold]=useState(false);
  const [on,turn]=useState(false);
  const [result,report]=useState('대기');
  const count=useRef(0);

  // 전환이 진행되는 동안 프레임마다 화면의 불투명도를 읽는다.
  function play() {
    const next=!on, target=document.getElementById('fade'), seen=[];
    hold(false);
    turn(next);
    const start=performance.now();
    requestAnimationFrame(function step(){
      const value=readOpacity(target);
      if(value!==null&&seen.at(-1)!==value)seen.push(value);
      if(performance.now()-start<1000)return requestAnimationFrame(step);
      const ordered=seen.every((v,i)=>!i||(next?v<seen[i-1]:v>seen[i-1]));
      report([++count.current,'회 값',seen.length,ordered?'순서대로':'뒤섞임','끝',seen.at(-1)].join(' '));
    });
  }

  return <div className={(held?'held ':'')+(on?'on':'')}>
    <button onClick={play}>부드럽게 바꾸기</button>
    <button onClick={()=>{hold(true);turn(v=>!v);}}>가운데에서 멈추기</button>
    <p>{result}</p>
    {names.map(name=><div className="card" key={name}>
      <div className={'item '+name} id={name}/>
    </div>)}
    <div className="fold"><div className="body"/></div>
    <div className="tail"/>
  </div>;
}
