import {useState} from 'react';

export default function App() {
  const [edit,setEdit]=useState({raw:'abcd',count:0});
  const [ticks,setTicks]=useState(0);
  const {raw,count}=edit;
  const value=raw.replaceAll('x','XX')
    .replaceAll('w','W').replaceAll('y','💙').replaceAll('한c','한글c');
  const shown=raw==='Z'?'':raw.includes('!')?'줄':value;
  return <div className="page">
    <p>Composition</p>
    <input type="text" aria-label="Code" value={shown} onChange={e=>{
      const raw=e.target.value;
      setEdit(old=>({raw,count:old.count+1}));
    }}/>
    <p>State {count} {raw||'-'} {shown||'-'} {ticks}</p>
    <button onClick={()=>setTicks(n=>n+1)}>Tick</button>
  </div>;
}
