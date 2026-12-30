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
  const events={onFocus:handle,onBlur:handle};
  return <div className="page">
    <p>Focus</p>
    <input id="a" aria-label="First" type="text" value={value} {...events}
      onChange={e=>{set(e.target.value);handle(e);}}/>
    <input id="b" aria-label="Second" type="text" value="b" readOnly {...events}/>
    <p className="subject">Match {(log.subject||'-')}</p><p className="ring">Ring {(log.ring||'-')}</p>
    <p className="inside">Within {(log.inside||'-')}</p><p>State {(log.state||'-')}</p>
  </div>;
}
