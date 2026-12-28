import {useState} from 'react';
import {call} from './generated/native.mjs';

export default function App() {
  const [message,setMessage]=useState('대기');
  async function format() {
    try {
      setMessage(await call('format','메모 73'));
    } catch (error) {
      setMessage(error.code==='UNAVAILABLE'?'웹 메모 73':'오류');
    }
  }
  return <div className="page">
    <p>모듈 호출</p>
    <p>{message}</p>
    <button onClick={format}>표시</button>
  </div>;
}
