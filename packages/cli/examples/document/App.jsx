import { useState } from 'react';

export default function App() {
  const [active, setActive] = useState(false);
  return <div className="panel">
    <p className="title">Studio</p>
    <p className={active ? 'active' : 'ready'}>{active ? 'Active' : 'Ready'}</p>
    <button id="start" disabled={active} onClick={() => setActive(true)}><span>Start</span></button>
    <button id="reset" onClick={() => setActive(false)}>Reset</button>
  </div>;
}
