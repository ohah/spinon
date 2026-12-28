import {useState} from 'react';

export default function App() {
  const [log,setLog]=useState('');
  function press(label){
    // Android의 렌더 큐가 탭 완료를 기다리는 동안 다음 입력을 보낸다.
    const ms=label==='L'?800:label==='A'||label==='R'?260:0;
    const until=performance.now()+ms;
    while(performance.now()<until){}
    setLog(value=>value+label);
  }
  return <div className="page">
    <p>{'결과 '+(log||'시작')}</p>
    {['A','B','C','D','E','L','R'].map(label=>
      <button key={label==='B'&&log.includes('R')?'new':label} onClick={()=>press(label)}>{label}</button>)}
  </div>;
}
