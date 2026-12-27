import { createRoot } from 'react-dom/client';
import { Counter } from './counter.jsx';

const root = createRoot(document.getElementById('app'));
root.render(<Counter />);
globalThis.unmount = () => root.unmount();
