import { find, read } from '../../renderer/fixture/view.mjs';
import { ref, shallowRef } from '@vue/runtime-core';
import { render } from 'spinon:template';

export function scenario() {
  const ready = ref(false), count = ref(0), items = ref(['a','b','c']);
  const calls = [];
  const activate = shallowRef(() => calls.push('old'));
  const component = { setup: () => ({ready, count, activate, items}), render };
  return {
    component, calls,
    update() { ready.value = true; items.value = ['c','d','a']; },
    replace() { activate.value = () => { calls.push('new'); count.value++; }; },
    check() {
      if (calls.join() !== 'new' || count.value !== 1) throw Error('이전 처리기 호출');
    },
  };
}

export async function exercise(app, first, flush) {
  const test = scenario();
  app.mount(test.component);
  const trace = [read(first())];
  const kept = find(first(),'c');
  test.update();
  await flush();
  if (!kept || kept !== find(first(),'c') || find(first(),'b')) throw Error('목록 동일성');
  trace.push(read(first()));
  test.replace();
  await flush();
  return { trace, ...test, recordClick() { test.check(); trace.push(read(first())); } };
}
