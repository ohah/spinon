import {useState} from 'react';

export default function App() {
  const [flipped,setFlipped] = useState(false);
  return <div className="page">
    <p className="title">배치 검사</p>
    <div className={flipped?'stack flipped':'stack'}>
      <div className="grow">
        <div className="navy"/>
        <div className="teal"/>
        <div className="orange"/>
      </div>
      <div className="shrink">
        <div className="blue"/>
        <div className="violet"/>
        <div className="pink"/>
      </div>
      <div className="wrap">
        <div className="mint"/>
        <div className="sky"/>
        <div className="purple"/>
        <div className="yellow"/>
        <div className="red"/>
      </div>
    </div>
    <button onClick={()=>setFlipped(v=>!v)}>{flipped?'원래 방향':'방향 바꾸기'}</button>
  </div>;
}
