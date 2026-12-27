import { useState } from 'react';

export default function useStep() {
  const [count, setCount] = useState(0);
  return [count, size => setCount(n => n + size * 1)];
}
