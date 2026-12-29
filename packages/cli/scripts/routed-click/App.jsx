import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [status,show]=useState('Loading');
  const session=useRef();
  useEffect(()=>{
    session.current=trace(show);
    return ()=>session.current.close();
  },[]);
  return <div className="page"><p>Routing</p><p>{status}</p>
    <a id="visit" href="/news" onClick={event=>session.current.link(event)}>Visit</a>
    <button id="back" onClick={event=>session.current.back(event)}>Return</button>
  </div>;
}
