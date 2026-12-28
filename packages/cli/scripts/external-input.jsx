import {useState} from 'react';
import {allowed,blocked} from './links.js';

export default function App() {
  const [status,setStatus]=useState('준비');
  function internal(event){
    event?.preventDefault?.();
    setStatus('앱 안에서 이동');
  }
  return <div className="page">
    <p>링크 검사</p>
    <p>{status}</p>
    <a href="#list" onClick={internal}>내부 이동</a>
    <a href={blocked} onClick={()=>setStatus('중복 처리')}>미등록 주소</a>
    <a href={allowed} onClick={()=>setStatus('중복 처리')}>등록 주소</a>
  </div>;
}
