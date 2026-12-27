import { createRoot } from 'react-dom/client';
import { flushSync } from 'react-dom';
import { exercise } from './view.jsx';

const mount = document.getElementById('mount');
const app = createRoot(mount);
const check = exercise(el => flushSync(() => app.render(el)), () => mount.firstChild);
check.replace();
const button = mount.firstChild.firstChild;
button.click();
check.check();
app.unmount();
button.click();
check.check();
if (mount.firstChild) throw Error('마운트 해제 실패');
globalThis.trace = check.trace;
