import { useState } from 'react';

export default function App() {
  const [value,setValue] = useState('대기');
  async function load() {
    const first = await import('./label.js');
    const second = await import('./label.js');
    setValue(first === second ? first.label : '중복 평가');
  }
  return <div>
    <p>모듈 교체</p>
    <p>{value}</p>
    <button onClick={load}>추가</button>
  </div>;
}
