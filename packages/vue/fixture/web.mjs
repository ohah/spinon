import { createApp, nextTick } from '@vue/runtime-dom';
import { exercise } from './view.mjs';
const container = document.getElementById('mount');
let app;
exercise({mount(component) { app = createApp(component); app.mount(container); }},
  () => container.firstChild, nextTick).then(result => {
  const button = container.firstChild.firstChild;
  globalThis.trace = result.trace;
  globalThis.finish = () => {
    result.recordClick();
    app.unmount();
    if (button.isConnected) throw Error('분리되지 않은 버튼');
    button.click();
    globalThis.detachedCalls = result.calls.slice();
    if (container.firstChild) throw Error('제거 뒤 잔여 요소');
    return result.trace;
  };
});
