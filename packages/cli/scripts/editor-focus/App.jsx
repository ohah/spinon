import {useEffect,useRef,useState} from 'react';
import {trace} from './trace.js';

export default function App(){
  const [value,set]=useState('a'),[log,show]=useState({});
  const session=useRef();
  useEffect(()=>{
    session.current=trace(show);
    return ()=>session.current.close();
  },[]);
  const handle=e=>session.current.handle(e);
  // 이전 런타임도 같은 소스로 DOM 전파를 측정한다.
  const events=typeof FocusEvent==='function'?{onFocus:handle,onBlur:handle}:{};
  return <div className="page">
    <p>Focus</p>
    <input id="a" aria-label="First" type="text" value={value} {...events}
      onChange={e=>{set(e.target.value);handle(e);}}/>
    <input id="b" aria-label="Second" type="text" value="b" readOnly {...events}/>
    <p>Events {log.events}</p><p>Links {log.links}</p>
    <p>App {log.handlers}</p><p>State {log.state}</p>
  </div>;
}
