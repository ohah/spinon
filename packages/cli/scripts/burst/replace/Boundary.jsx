import {useEffect,useLayoutEffect,useState} from 'react';

// 개발 수집기가 이 두 상수를 시험 조건에 맞춰 고정한다.
const padding=242;
const move=false;

export default function App(){
  // 한 커밋의 256개 문서 연산 안에서 숨긴 자손을 준비한다.
  const [ready,add]=useState(0);
  useLayoutEffect(()=>{
    if(ready<padding)add(Math.min(padding,ready+48));
  },[ready]);
  const [started,start]=useState(0);
  const [changed,change]=useState(false);
  const [final,finish]=useState(0);
  useEffect(()=>{
    if(!started)return;
    const timer=setTimeout(()=>change(true),230);
    return ()=>clearTimeout(timer);
  },[started]);
  const press=changed?()=>finish(n=>n+1):()=>start(n=>n+1);
  return <div className="page">
    <p>{'결과 '+started+' '+Number(changed)+' '+final}</p>
    <button style={{'--top':changed&&move?'332px':'200px'}}
      onClick={final===2?undefined:press}>처음</button>
    <div className="padding">{Array.from({length:ready},(_,i)=><div key={i}/>)}</div>
  </div>;
}
