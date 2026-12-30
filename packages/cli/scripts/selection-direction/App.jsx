import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [log,show]=useState({requested:'-',observed:'-',events:'-',state:'-'}),[value,set]=useState('abcde');
  const session=useRef();
  useEffect(()=>{
    session.current=trace(show,set);
    return ()=>session.current.close();
  },[]);
  return <div className="page">
    <p>Direction</p>
    <input aria-label="Code" type="text" value={value} onChange={e=>session.current.change(e)}/>
    <p>Request {log.requested}</p><p>Later {log.observed}</p><p>Events {log.events}</p><p>State {log.state}</p>
  </div>;
}
