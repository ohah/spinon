import { useState } from 'react';

export default function App() {
  const [step, setStep] = useState(0);
  const names = step === 0 ? ['가람', '나래'] : step === 1 ? ['나래', '가람'] : [];
  return <div className="page">
    <p>출석 기록</p>
    <ul>{names.map(name => <li key={name}><p>{name}</p></li>)}</ul>
    <ul><li><button onClick={() => setStep((step + 1) % 3)}>
      {['순서 바꾸기', '모두 지우기', '복원'][step]}
    </button></li></ul>
    <div className="space"></div>
    <ul><li><p>화면 밖</p></li></ul>
  </div>;
}
