import {useEffect,useState} from 'react';

export default function App() {
  const [step,setStep]=useState(0);
  const [counts,setCounts]=useState([0,0,0]);
  useEffect(()=>{
    if(!step||step===81)return;
    const timer=setTimeout(()=>setStep(step+1),50);
    return ()=>clearTimeout(timer);
  },[step]);
  const index=step===0?0:step<81?1:2;
  function press(){
    setCounts(values=>values.map((value,i)=>value+Number(index===i)));
    if(!step)setStep(1);
  }
  return <div className="page">
    <p>터치 확인</p>
    <p>{'호출 '+counts.join(' ')}</p>
    <p>{'대상 '+step}</p>
    <button key={step} onClick={counts[2]?undefined:press}>{['처음','교체','최종'][index]}</button>
  </div>;
}
