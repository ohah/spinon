import {useState} from 'react';

export default function App() {
  const [edit,setEdit]=useState({raw:'',count:0});
  const [key,setKey]=useState(0);
  const {raw,count}=edit;
  const value=raw.replaceAll('ㅎ','H').replaceAll('한','K').replaceAll('중','M');
  const alternate=value==='K'||value==='KM';
  return <div className="page">
    <p>Composition</p>
    <input key={key} type="text" aria-label="Code" value={value}
      inputMode={alternate?'email':undefined} enterKeyHint={alternate?'done':undefined}
      onChange={e=>{
        const raw=e.target.value;
        setEdit(old=>({raw,count:old.count+1}));
      }}/>
    <p>State {count} {raw||'-'} {value||'-'}</p>
    <button onClick={()=>{setEdit({raw:'',count:0});setKey(key+1);}}>Reset</button>
  </div>;
}
