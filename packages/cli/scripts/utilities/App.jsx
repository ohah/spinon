import {useState} from 'react';

const classes = 'flex items-center gap-2 rounded-md bg-brand-600 p-4 text-white font-semibold hover:bg-brand-700 sm:p-6';
export default function App() {
  const [active,setActive]=useState(true);
  return <div className="page">
    <p className="title">스타일 검사</p>
    <div className={active?'sample '+classes:'sample'}>
      <div className="square"/>
      <p className="label">예제</p>
    </div>
    <button onClick={()=>setActive(v=>!v)}>{active?'해제':'적용'}</button>
  </div>;
}
