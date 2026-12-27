import { useState } from 'react';
import icon from '../../../../assets/spinon-icon-192.png';

export default function App() {
  const [code, setCode] = useState('');
  const [saves, setSaves] = useState(0);
  const reset = () => {
    setCode('');
    setSaves(0);
  };
  return <div className="page">
    <div className="brand">
      <img alt="스피논" src={icon} />
      <p className="title">출석 기록</p>
    </div>
    <input type="text" aria-label="번호" placeholder="번호" value={code}
      onChange={event => setCode(event.target.value)} />
    <button disabled={!code || saves > 0} onClick={() => setSaves(n => n + 1)}>
      <span>저장</span>
    </button>
    <p className="status">{saves ? '저장 ' + saves + '회' : code ? '입력 ' + code : '기록 없음'}</p>
    <ul>{saves > 0 && <li><p>{'참가자 ' + code}</p></li>}</ul>
    <a href="#reset" onClick={reset}>다시 쓰기</a>
  </div>;
}
