import {useEffect,useState} from 'react';

export default function App() {
  const [started,start]=useState(0);
  const [changed,replace]=useState(false);
  const [final,finish]=useState(0);
  useEffect(()=>{
    if(!started)return;
    const timer=setTimeout(()=>replace(true),230);
    return ()=>clearTimeout(timer);
  },[started]);
  const press=changed?()=>finish(n=>n+1):()=>start(n=>n+1);
  return <div className="page">
    <p>{'결과 '+started+' '+final}</p>
    <button key={changed?'after':'before'} onClick={final?undefined:press}>{changed?'교체':'처음'}</button>
  </div>;
}
