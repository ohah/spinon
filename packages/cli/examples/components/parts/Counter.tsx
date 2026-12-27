import { useState } from 'react';
import Label from './Label.jsx';

export default function Counter({ name }: { name: string }) {
  const [value, setValue] = useState(0);
  return <div>
    <Label name={name} value={value} />
    <button onClick={() => setValue(n => n + 1)}>Add</button>
  </div>;
}
