import { find, read } from '../../renderer/fixture/view.mjs';
import View from './View.svelte';

export async function exercise(root, first, flush) {
  const view = root.mount(View);
  const trace = [read(first())];
  const kept = find(first(),'c');
  view.update();
  await flush();
  if (!kept || kept !== find(first(),'c') || find(first(),'b')) throw Error('목록 동일성');
  trace.push(read(first()));
  view.replace();
  await flush();
  function check() {
    if (view.history().join() !== 'new') throw Error('처리기 호출 기록 오류');
  }
  return { trace, check, history:view.history, recordClick() { check(); trace.push(read(first())); } };
}
