import {useState} from 'react';

const hints = [undefined, 'DONE', 'go', 'next', 'previous', 'enter', 'send', undefined, 'search', undefined];

export default function App() {
  const [index, setIndex] = useState(0);
  const [value, setValue] = useState('');
  const mode = index < 8 ? 'search' : index === 8 ? 'email' : undefined;
  const hint = hints[index];
  return <div className="page">
    <p>Keyboard</p>
    <input type="text" aria-label="Code" value={value} inputMode={mode} enterKeyHint={hint}
      onChange={event => {
        const text = event.target.value;
        setValue(text);
        if (!index && text === '73') setIndex(1);
      }} />
    <button disabled={index === hints.length - 1} onClick={() => {
      if (index === 1) setValue('A' + value);
      setIndex(index + 1);
    }}>Next</button>
    <p>{index + ' ' + (hint || 'default') + ' ' + (value || '-')}</p>
  </div>;
}
