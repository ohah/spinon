import {useState} from 'react';

const modes = [undefined, 'NUMERIC', 'decimal', 'tel', 'email', 'url', 'search', 'text', 'numeric', undefined];

export default function App() {
  const [index, setIndex] = useState(0);
  const [value, setValue] = useState('');
  const mode = modes[index];
  return <div className="page">
    <p>Keyboard</p>
    <input type="text" aria-label="Code" value={value} inputMode={mode}
      onChange={event => {
        const text = event.target.value;
        setValue(text);
        if (!index && text === '73') setIndex(1);
      }} />
    <button disabled={index === modes.length - 1} onClick={() => {
      if (index === 1) setValue('A' + value);
      setIndex(index + 1);
    }}>Next</button>
    <p>{index + ' ' + (mode || 'default') + ' ' + (value || '-')}</p>
  </div>;
}
