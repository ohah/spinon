import {useState} from 'react';

export default function App() {
  const [phase, setPhase] = useState(0);
  const [edit, setEdit] = useState({value:'A💙한', count:0});
  const {value,count} = edit;
  const next = () => {
    if (phase === 0) setEdit({value:'B',count});
    setPhase(n => n+1);
  };
  return <div className="page">
    <p>Read only</p>
    <input type="text" aria-label="Code" value={value} disabled={phase===4}
      readOnly={phase===5?undefined:phase!==2}
      onChange={e=>{
        const value=e.target.value;
        setEdit(old=>({value,count:old.count+1}));
      }}/>
    <p>State {phase} {count} {value}</p>
    <button onClick={next}>Next</button>
  </div>;
}
