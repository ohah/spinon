import { useState } from 'react';

export function Counter() {
  const [value, update] = useState(0);
  return <button onClick={() => update(n => n + 1)}>{value}</button>;
}
