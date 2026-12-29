import { useState } from 'react';

export default function App() {
  const [state,setState]=useState({value:'a💙bc',count:0});
  const [tick,setTick]=useState(0);
  const [result,setResult]=useState('Ready');
  const range=(start,end)=>{
    const field=document.getElementById('code');
    if(typeof field?.setSelectionRange!=='function'){
      setResult('Missing');
      return;
    }
    field.setSelectionRange(start,end);
    setResult('Requested '+start+' '+end);
  };
  return <div className="page">
    <p>Selection</p>
    <input type="text" id="code" aria-label="Code" value={state.value}
      onChange={event=>{
        const value=event.target.value;
        setState(previous=>({value,count:previous.count+1}));
      }}/>
    <p>State {state.count} {state.value} {tick}</p>
    <p>{result}</p>
    <button onClick={()=>range(1,3)}>Middle</button>
    <button onClick={()=>range(3,1)}>Reverse</button>
    <button onClick={()=>range(2,99)}>Tail</button>
    <button onClick={()=>setTick(n=>n+1)}>Tick</button>
  </div>;
}
