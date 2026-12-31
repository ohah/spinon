import {useState} from 'react';
import {observe,props} from './trace.js';

export default function App(){
  const [step,set]=useState(0),[log,show]=useState('-');
  const p=props(step);
  function next(){show(observe());set(step+1);}
  return <div className="page">
    <p>Check</p>
    <input id="field" aria-label="Code" type="text" value="7" required={p.required}
      readOnly={p.locked} disabled={p.disabled} onChange={()=>{}}/>
    <button onClick={next}>Next</button>
    <p className="mark">Rule</p><p className="access">Edit</p>
    <p>State {step} {log}</p>
  </div>;
}
