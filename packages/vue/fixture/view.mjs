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

function find(parent, id) {
  if (parent.nodeType === 1 && parent.getAttribute('id') === id) return parent;
  for (let c = parent.firstChild; c; c = c.nextSibling) {
    const found = find(c,id);
    if (found) return found;
  }
}

function read(el) {
  if (el.nodeType === 3) return el.nodeValue;
  const attrs = {};
  for (const name of ['alt','class','disabled','href','id','src','type','value']) {
    const value = name === 'value' && el.localName === 'input' && typeof el.value === 'string'
      ? el.value : el.getAttribute(name);
    if (value !== null) attrs[name] = value;
  }
  const children = [];
  for (let c = el.firstChild; c; c = c.nextSibling) {
    if (c.nodeType !== 8 && !(c.nodeType === 3 && !c.nodeValue)) children.push(read(c));
  }
  return [el.nodeName,attrs,children];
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
