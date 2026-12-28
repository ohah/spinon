import { flushSync, mount, unmount, tick } from 'svelte';
import { exercise } from './view.mjs';

const target = document.getElementById('mount');
let component;
exercise({mount(view) {
  component = mount(view,{target});
  flushSync();
  return component;
}}, () => target.firstElementChild, tick).then(result => {
  const button = target.querySelector('button');
  globalThis.trace = result.trace;
  globalThis.finish = async () => {
    result.recordClick();
    await unmount(component);
    if (button.isConnected || target.firstElementChild) throw Error('분리되지 않은 요소');
    button.click();
    globalThis.detachedCalls = result.history();
    return result.trace;
  };
});
