import {useState} from 'react';

export default function App() {
  const [active,setActive]=useState(false);
  const theme=active?{'--delta':'2em','--Delta':'32px','--ink':'#126b5b'}:null;
  return <div className="page">
    <p className="title">변수 검사</p>
    <div className="board" style={theme}>
      <div className={active?'flag active':'flag'}/>
      <div id="panel" className="panel"><div className="stripe"/></div>
    </div>
    <div className="outside"/>
    <button onClick={()=>setActive(v=>!v)}>{active?'변수 제거':'변수 설정'}</button>
  </div>;
}
