import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [log,show]=useState({script:'Waiting',detached:'-',live:'-',position:'-'}),[value,set]=useState('a💙bc');
  const session=useRef();
  useEffect(()=>{
    session.current=trace(show,set);
    return ()=>session.current.close();
  },[]);
  return <div className="page">
    <p>Notices</p>
    <input aria-label="Code" type="text" value={value} onChange={e=>session.current.change(e)}/>
    <p>Groups {log.script}</p><p>Other {log.detached}</p><p>Live {log.live} {log.position}</p><p>State {value||'-'}</p>
  </div>;
}
