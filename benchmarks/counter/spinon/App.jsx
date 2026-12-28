import { useState } from 'react';

export default function Counter() {
  const [count, setCount] = useState(0);
  return <div>
    <p>{'Count ' + count}</p>
    <div className="row">
      <button onClick={() => setCount(n => Math.min(3, n + 1))}>Add</button>
      <button onClick={() => setCount(n => Math.max(0, n - 1))}>Remove</button>
    </div>
    {[1, 2, 3].slice(0, count).map(n => <p key={n}>{'Item ' + n}</p>)}
  </div>;
}
