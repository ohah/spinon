import reconciler from 'react-reconciler';
import { ConcurrentRoot, DefaultEventPriority, NoEventPriority } from 'react-reconciler/constants.js';

import { appId, attributes, createPublisher, insert, remove } from '@spinon/renderer';

export function createAppRoot(host = globalThis.spinon, refresh = false, sourceAttribute = null) {
  const id = appId(host);
  return createRoot(host, id, refresh, sourceAttribute);
}

export function createDocumentRoot(host = globalThis.spinon) {
  return createRoot(host, 0);
}

function createRoot(host, id, refresh = false, sourceAttribute = null) {
  const publisher = createPublisher(host, id);
  const { container, fail, publish, check } = publisher;
  const context = {};
  let priority = NoEventPriority;
  function propsFor(type, props) {
    try { return attributes(type, props, sourceAttribute); }
    catch (cause) { fail(cause); throw cause; }
  }
  const renderer = reconciler({
    isPrimaryRenderer: true,
    supportsMutation: true,
    getRootHostContext: () => context,
    getChildHostContext: () => context,
    getPublicInstance: () => null,
    prepareForCommit: () => null,
    resetAfterCommit: publish,
    shouldSetTextContent: () => false,
    createInstance: (type, props) => ({ type, ...propsFor(type, props), children: [] }),
    createTextInstance: text => ({ type: '#text', text, children: [] }),
    commitTextUpdate(instance, previous, text) { instance.text = text; },
    commitUpdate(instance, type, previous, props) {
      Object.assign(instance, propsFor(type, props));
    },
    appendInitialChild(parent, child) { parent.children.push(child); },
    appendChild: insert,
    appendChildToContainer: insert,
    insertBefore: insert,
    insertInContainerBefore: insert,
    removeChild: remove,
    removeChildFromContainer: remove,
    clearContainer(parent) { parent.children.length = 0; },
    finalizeInitialChildren: () => false,
    maySuspendCommit: () => false,
    shouldAttemptEagerTransition: () => false,
    resolveEventTimeStamp: () => -1.1,
    resolveEventType: () => null,
    trackSchedulerEvent() {},
    detachDeletedInstance() {},
    setCurrentUpdatePriority(next) { priority = next; },
    getCurrentUpdatePriority: () => priority,
    resolveUpdatePriority: () => priority || DefaultEventPriority,
    scheduleTimeout: setTimeout,
    cancelTimeout: clearTimeout,
    noTimeout: -1,
  });
  if (refresh) renderer.injectIntoDevTools();
  const root = renderer.createContainer(container, ConcurrentRoot, null, false, null, '', fail, fail, fail, null);
  host.onEvent((id, value, height, event) => {
    if (publisher.failed) return;
    if (id === 0) {
      if (!Number.isFinite(value) || value < 0 || !Number.isFinite(height) || height <= 0) return;
      const listeners = [...publisher.handlers.values()].filter(handler => handler.viewport);
      if (listeners.length) renderer.flushSyncFromReconciler(() => {
        for (const { viewport } of listeners) viewport(value, height);
      });
      check();
      return;
    }
    const handler = publisher.handlers.get(id);
    if (!handler) return;
    const { click, change } = handler;
    if (event?.type?.startsWith('transition')) {
      const receive = handler.transitions?.get(event.type);
      if (receive) renderer.flushSyncFromReconciler(() => receive(event));
    } else if (event?.type === 'focus' || event?.type === 'blur') {
      const receive = handler[event.type];
      if (receive) renderer.flushSyncFromReconciler(() => receive(event));
    } else if (value === undefined && click) {
      renderer.flushSyncFromReconciler(() => event === undefined ? click() : click(event));
    }
    if (typeof value === 'string' && change) {
      const target = {value};
      renderer.flushSyncFromReconciler(() => change(event ?? {target, currentTarget:target}));
    }
    check();
  });
  function render(element) {
    check();
    renderer.updateContainerSync(element, root, null, null);
    renderer.flushSyncWork();
    check();
  }
  return {
    render,
    unmount() { render(null); },
    inspect: publisher.inspect,
  };
}
