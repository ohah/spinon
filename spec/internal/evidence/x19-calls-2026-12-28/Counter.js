import R, { useState } from 'react';
import Label from './Label.ts';

export default function Counter({ name }) {
  const [value, setValue] = useState(0);
  return R.createElement('div', null,
    R.createElement(Label, { name, value }),
    R.createElement('button', { onClick: () => setValue(n => n + 1) }, 'Add'));
}
