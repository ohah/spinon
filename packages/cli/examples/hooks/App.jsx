import { useState } from 'react';
import { useCount } from './useCount.ts';

export default function App() {
  const [name, setName] = useState('');
  const [count, add] = useCount();
  return <div className="panel">
    <p className="title">Counter</p>
    <input type="text" aria-label="Name" placeholder="Name" value={name}
      onChange={event => setName(event.target.value)} />
    <p className="output">{name || 'Guest'} / {count}</p>
    <button onClick={add}>Add</button>
  </div>;
}
