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
  host.onEvent((id,value,_height,event)=>{
    if (!component || publisher.failed) return;
    const handler = publisher.handlers.get(id);
    if (event?.type?.startsWith('transition')) {
      const receive = handler?.transitions?.get(event.type);
      if (receive) update(() => receive(event));
    } else if (event?.type === 'focus' || event?.type === 'blur') {
      const receive = handler?.[event.type];
      if (receive) update(() => receive(event));
    } else if (value === undefined && handler?.click) {
      update(() => event === undefined ? handler.click() : handler.click(event));
    }
    if (typeof value === 'string' && handler?.change) {
      const target = {value};
      update(() => handler.change(event ?? {target,currentTarget:target}));
    }
  });
  return {
    mount(view,props = {}) {
      check();
      if (component || closing) throw new Error('이미 마운트된 문서입니다');
      update(() => {
        component = mount(view,{target:container,props,renderer});
        // flushSync가 onMount를 실행하기 전에 렌더러의 첫 문서를 공개한다.
        commit();
        if (publisher.failed) {
          // 발행하지 못한 루트의 예약 효과를 해제하고 최초 거절 사유를 유지한다.
          unmount(component,{outro:false}).catch(fail);
          component = null;
        }
      });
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
