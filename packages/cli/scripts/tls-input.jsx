import {useState} from 'react';
import {url,integrity} from './target.js';

export default function App() {
  const [status,setStatus]=useState('대기');
  async function request() {
    setStatus('전송 중');
    try {
      const result=await fetch(url,{credentials:'omit',redirect:'error'});
      if (result.status!==200) return setStatus('HTTP '+result.status);
      if (!integrity) return setStatus('인증 실패');
      const value=await result.json();
      const ok=value.name==='react' && value.version==='19.2.8' && value.dist?.integrity===integrity;
      setStatus(ok?'200 react 19.2.8 일치':'응답 불일치');
    } catch (error) {
      setStatus(error instanceof TypeError?'TypeError':'오류 '+error.name);
    }
  }
  return <div className="page">
    <p className="title">HTTPS 검사</p>
    <p>{status}</p>
    <button disabled={status!=='대기'} onClick={request}>확인</button>
  </div>;
}
