import { useState } from 'react';
import Counter from './parts/Counter.tsx';

export default function App() {
  const [name, setName] = useState('');
  return <div className="panel">
    <p className="title">Studio</p>
    <input type="text" aria-label="Name" placeholder="Name" value={name}
      onChange={event => setName(event.target.value)} />
    <Counter name={name || 'Guest'} />
  </div>;
}
