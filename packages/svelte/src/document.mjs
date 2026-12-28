import { mount, unmount, flushSync, tick } from 'svelte';
import { appId, createPublisher } from '@spinon/renderer';
import renderer, { project } from './renderer.mjs';

function createRoot(host,id) {
  const publisher = createPublisher(host,id,project);
  const {container, publish, fail, check} = publisher;
  let component, closing;
  let pending = false;
  function commit() {
    if (pending) {
      pending = false;
      publish();
    }
  }
  Object.assign(container, {
    kind:'fragment', parent:null,
    schedule() {
      if (pending || publisher.failed) return;
      pending = true;
      Promise.resolve().then(commit);
    },
  });
  function update(fn) {
    check();
    try { flushSync(fn); } catch (cause) { fail(cause); }
    commit();
    check();
  }
  host.onEvent((id,value)=>{
    if (!component || publisher.failed) return;
    const handler = publisher.handlers.get(id);
    if (value === undefined && handler?.click) update(() => handler.click());
    if (typeof value === 'string' && handler?.change) {
      const target = {value};
      update(() => handler.change({target,currentTarget:target}));
    }
  });
  return {
    mount(view,props = {}) {
      check();
      if (component || closing) throw new Error('이미 마운트된 문서입니다');
      update(() => { component = mount(view,{target:container,props,renderer}); });
      return component;
    },
    async flush() {
      await tick();
      commit();
      check();
    },
    async unmount() {
      check();
      if (closing) return closing;
      if (!component) return;
      const previous = component;
      component = null;
      closing = (async () => {
        try { await unmount(previous,{outro:false}); } catch (cause) { fail(cause); }
        commit();
        check();
      })();
      try { await closing; } finally { closing = null; }
    },
    inspect:publisher.inspect,
  };
}

export function createDocumentRoot(host = globalThis.spinon) { return createRoot(host,0); }
export function createAppRoot(host = globalThis.spinon) { return createRoot(host,appId(host)); }
