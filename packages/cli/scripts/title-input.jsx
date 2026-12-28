import {useState} from 'react';

// 같은 문단을 재사용하므로 이전 장면의 접근성 역할을 지워야 한다.
export default function App() {
  const [step,setStep] = useState(0);
  const id = 'spinon-screen-title';
  const labels = ['유효','미지정','중복','공백','복구'];
  return <div className="page">
    <p>{labels[step]}</p>
    <p id={step===1?null:id}>{step===3?'   ':step===4?'다음 제목':'화면 제목'}</p>
    {step===2 && <p id={id}>추가 제목</p>}
    <button onClick={()=>setStep((step+1)%5)}>다음</button>
  </div>;
}
