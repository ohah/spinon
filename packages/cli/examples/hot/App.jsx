import { useState } from 'react';
import { label } from './label.js';

export default function App() {
  const [count,setCount] = useState(0);
  return <div>
    <p>모듈 교체</p>
    <p>{label(count)}</p>
    <button onClick={()=>setCount(count+1)}>추가</button>
  </div>;
}
