import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [log,show]=useState('Loading'),[value,set]=useState('');
  const session=useRef();
  useEffect(()=>{
    session.current=trace(show,set);
    return ()=>session.current.close();
  },[]);
  return <div className="page">
    <p>Editor</p>
    <input aria-label="Code" type="text" value={value} onChange={e=>session.current.change(e)}/>
    <p>{log}</p><p>State {value||'-'}</p>
  </div>;
}
