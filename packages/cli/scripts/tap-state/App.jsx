import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [log,show]=useState('Ready');
  const current=useRef();
  useEffect(()=>{
    current.current=trace(show);
    return ()=>current.current.close();
  },[]);
  const hit=key=>()=>current.current.hit(key);
  return <div className="page">
    <p>Tap</p>
    <button id="A" onClick={hit('A')}>First</button>
    <button id="B" onClick={hit('B')}>Second</button>
    <button id="C" onClick={hit('C')} disabled>Off</button>
    <p id="lamp" className="lamp">Lamp</p><p>{log}</p>
  </div>;
}
