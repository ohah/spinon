import { useState } from 'react';

export default function App() {
  const [name, setName] = useState('');
  return <div className="panel">
    <p className="title">Studio</p>
    <input type="text" aria-label="Name" placeholder="Name" value={name}
      onChange={event => setName(event.target.value)} />
    <p className="output">{name || 'Ready'}</p>
    <button id="clear" onClick={() => setName('')}>Clear</button>
    <div className="space" />
    <button id="end" onClick={() => setName('Done')}>Done</button>
  </div>;
}
