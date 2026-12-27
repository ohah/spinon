import { createElement as show } from 'react';

export default function Label({ name, value }: { name: string, value: number }) {
  return show('p', { className: 'output' }, name, ' · ', value);
}
