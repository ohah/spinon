import {useState} from 'react';
import {LocalWebView} from '@spinon/react/local-web-view';

export default function App(){
  const [step,setStep]=useState(0);
  const update=step%3===1;
  return <div className="page">
    <p>열람 {step}</p>
    {step%3!==2 && <LocalWebView title={update?'수정 안내':'책갈피'}
      text={update?'<b>표지</b> & 두 번째':'한 줄로 읽는 여행 기록'}/>}
    <button onClick={()=>setStep(step+1)}>다음</button>
  </div>;
}
