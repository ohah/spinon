import {useState} from 'react';

export default function App(){
  const [count,setCount]=useState(0);
  return <div className="page">
    <p>{'결과 '+count}</p>
    <button onClick={()=>setCount(n=>n+1)}>기록</button>
  </div>;
}
