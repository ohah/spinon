import { Counter } from './counter.jsx';
import { createButtonRoot } from './button-host.mjs';

const root = createButtonRoot();
const callbacks = [];
globalThis.example = {
  ...root,
  callbacks,
  counter() { root.render(<Counter />); },
  show(label, text = 'same') {
    const handler = label == null ? null : () => {
      callbacks.push(label);
      if (label === 'throw') throw Error('example-callback');
    };
    root.render(<button onClick={handler}>{text}</button>);
  },
};
