import {useEffect,useState} from 'react';

export default function App(){
  const [stage,advance]=useState(0);
  const [calls,record]=useState(0);
  useEffect(()=>{
    if(!stage||stage>=6) return;
    const id=setTimeout(()=>advance(stage+1),1900);
    return ()=>clearTimeout(id);
  },[stage]);
  function activate(){
    record(n=>n+1);
    advance(1);
  }
  return <div className="page">
    <p>버튼 이름</p>
    <p>{'단계 '+stage+' 호출 '+calls}</p>
    {stage<2&&<button className={stage?'gone':'shown'} aria-label="Continue" onClick={activate}>Continue</button>}
    {stage===3&&<button aria-label="" onClick={()=>record(100)}>Fallback</button>}
    {stage===4&&<button aria-label="   " onClick={()=>record(100)}>Space</button>}
    {stage===5&&<button aria-label="" onClick={()=>record(100)}></button>}
    {stage===6&&<button aria-label="Named" onClick={()=>record(100)}>Other</button>}
  </div>;
}
