import {useState} from 'react';

export default function App() {
  const [wide,setWide] = useState(false);
  return <div className="page">
    <p className="title">격자 검사</p>
    <div className="board">
      <div className="rail"/>
      <div className="grid">
        <div className="marker"/>
        <p className={wide?'label wide':'label'}>MMMMM MMMMM</p>
        <div className="band">
          <div className="key"/>
          <div className="fill"/>
        </div>
        <div className="tag"/>
      </div>
    </div>
    <button onClick={()=>setWide(v=>!v)}>{wide?'한 칸으로':'두 칸으로'}</button>
  </div>;
}
