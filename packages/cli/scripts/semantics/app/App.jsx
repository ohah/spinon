import {useState} from 'react';
import logo from './icon.png';

export default function App(){
  const [active,setActive]=useState(false);
  return <div className="page">
    <p id="spinon-screen-title">조사 시험</p>
    <img alt="확인 그림" src={logo} />
    <input aria-label="입력 이름" placeholder="입력 안내" value="private-value-931" onChange={()=>{}} />
    <button onClick={()=>setActive(v=>!v)}>{active?'원래대로':'변경하기'}</button>
    <button disabled={!active} aria-label={active?'제출하기':''} onClick={()=>{}}></button>
    <ul aria-label="고정 목록">
      <li><p>첫 행</p></li>
      <li><p>마지막 행</p></li>
    </ul>
    <a href="#private-destination-717">복귀 링크</a>
    <p className="gone">숨은 본문</p>
  </div>;
}
