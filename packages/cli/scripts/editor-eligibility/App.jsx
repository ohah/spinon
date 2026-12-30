import {useState} from 'react';
import {observe,props} from './trace.js';

export default function App(){
  const [step,advance]=useState(0),[value,set]=useState(''),[log,show]=useState('-');
  const p=props(step,value);
  function change(e){observe();set(e.target.value);}
  function next(){const result=observe();if(step===5)show(result);else advance(step+1);}
  return <div className="page">
    <p>Editor</p>
    <input id="field" aria-label="Code" type="text" value={p.value} readOnly={p.locked}
      disabled={p.disabled} placeholder={p.hint} onChange={change}/>
    <button onClick={next}>Next</button>
    <p className="access">Access</p><p className="hint">Hint</p><p className="use">Use</p>
    <p>State {step} {log}</p>
  </div>;
}
