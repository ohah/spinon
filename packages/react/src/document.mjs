import reconciler from 'react-reconciler';
import { ConcurrentRoot, DefaultEventPriority, NoEventPriority } from 'react-reconciler/constants.js';

const html = 'http://www.w3.org/1999/xhtml';
const fields = new Map([
  ['div', []], ['button', ['disabled']], ['span', []], ['input', ['type', 'value', 'disabled', 'placeholder']],
  ['img', ['src', 'alt']], ['p', []], ['a', ['href']], ['ul', []], ['li', []],
]);

function attributes(type, props, sourceAttribute) {
  const allowed = fields.get(type);
  if (!allowed) throw new TypeError('지원하지 않는 요소 ' + type);
  if ((type === 'img' || type === 'input') && props.children != null) {
    throw new TypeError(type + '에는 자식을 넣을 수 없습니다');
  }
  const attrs = new Map();
  let click = null;
  let change = null;
  let viewport = null;
  for (const [key, value] of Object.entries(props)) {
    if (key === 'children') continue;
    if (key === sourceAttribute && typeof value === 'string' && /^[1-9]\d{0,14}$/.test(value)) {
      attrs.set(key, value);
      continue;
    }
    if (type === 'button' && key === 'data-spinon-back') {
      if (value == null) continue;
      if (value !== 'true' || typeof props.onClick !== 'function') {
        throw new TypeError('data-spinon-back에는 문자열 true와 onClick이 필요합니다');
      }
      attrs.set(key, value);
      continue;
    }
    if (type === 'div' && key === 'onViewportChange') {
      if (value != null) {
        if (typeof value !== 'function') throw new TypeError('onViewportChange는 함수여야 합니다');
        viewport = value;
        attrs.set('data-spinon-viewport', '');
      }
      continue;
    }
    if (type === 'div' && key === 'style') {
      if (value == null) continue;
      const height = value.height;
      if (typeof value !== 'object' || Object.keys(value).length !== 1 || !Object.hasOwn(value, 'height') ||
          !Number.isSafeInteger(height) || height < 0 || height > 16_777_215) {
        throw new TypeError('div의 style은 정수 높이만 지원합니다');
      }
      attrs.set('style', 'height:' + height + 'px');
      continue;
    }
    if (key === 'onChange' && type === 'input') {
      if (value != null && typeof value !== 'function') throw new TypeError('onChange는 함수여야 합니다');
      change = value ?? null;
      continue;
    }
    if (key === 'onClick' && (type === 'button' || type === 'a')) {
      if (value != null && typeof value !== 'function') throw new TypeError('onClick은 함수여야 합니다');
      click = value ?? null;
      continue;
    }
    if (key !== 'id' && key !== 'className' && key !== 'aria-label' && !allowed.includes(key)) {
      throw new TypeError('지원하지 않는 속성 ' + type + '.' + key);
    }
    if (value == null) continue;
    if (key === 'disabled') {
      if (typeof value !== 'boolean') throw new TypeError('disabled는 불리언이어야 합니다');
      if (value) attrs.set(key, '');
    } else {
      if (typeof value !== 'string') throw new TypeError(key + '에는 문자열이 필요합니다');
      attrs.set(key === 'className' ? 'class' : key, value);
    }
  }
  return { attrs, viewport, click: attrs.has('disabled') ? null : click, change: attrs.has('disabled') ? null : change };
}

function remove(parent, child) {
  const i = parent.children.indexOf(child);
  if (i < 0) throw new Error('부모에 없는 자식입니다');
  parent.children.splice(i, 1);
}

function insert(parent, child, before = null) {
  if (before === child) return;
  if (parent.children.includes(child)) remove(parent, child);
  const i = before === null ? parent.children.length : parent.children.indexOf(before);
  if (i < 0) throw new Error('기준 노드가 없습니다');
  parent.children.splice(i, 0, child);
}

// 같은 React 인스턴스는 이동해도 문서 ID를 보존한다. 이전 묶음의 자식과 속성은 복사본으로 읽는다.
function prepare(container, previous, allocate) {
  if (container.children.length > 1 || container.children[0]?.type === '#text') {
    throw new TypeError('문서에는 루트 요소 하나만 허용됩니다');
  }
  const next = new Map();
  const handlers = new Map();
  const ops = [];
  function visit(instance) {
    const old = previous.get(instance);
    const { type, text, children, attrs, click, change, viewport } = instance;
    const id = instance === container ? container.id : old?.id ?? allocate();
    next.set(instance, { id, text, attrs, children: children.slice() });
    if (type === '#text') {
      if (!old) ops.push({ type: 'createText', id, data: text });
      else if (old.text !== text) ops.push({ type: 'setText', node: id, data: text });
      return;
    }
    if (!old && instance !== container) ops.push({ type: 'createElement', id, name: type, namespace: html });
    for (const name of old?.attrs.keys() ?? []) {
      if (!attrs.has(name)) ops.push({ type: 'removeAttribute', node: id, name });
    }
    for (const [name, value] of attrs) {
      if (old?.attrs.get(name) !== value) ops.push({ type: 'setAttribute', node: id, name, value });
    }
    if (click || change || viewport) handlers.set(id, {click, change, viewport});
    const retained = new Set(children);
    const order = [];
    for (const child of old?.children ?? []) {
      if (retained.has(child)) order.push(child);
      else ops.push({ type: 'remove', parent: id, node: previous.get(child).id });
    }
    for (const child of children) visit(child);
    for (let i = 0; i < children.length; i++) {
      const child = children[i];
      if (order[i] === child) continue;
      const j = order.indexOf(child, i);
      if (j >= 0) order.splice(j, 1);
      const node = next.get(child).id;
      if (i === order.length) ops.push({ type: 'append', parent: id, node });
      else ops.push({ type: 'insertBefore', parent: id, node, before: next.get(order[i]).id });
      order.splice(i, 0, child);
    }
  }
  visit(container);
  return { next, handlers, ops };
}

// 앱 셸은 파서가 만든 기존 노드다. 외부 키를 상수로 가정하거나 기존 자식을 덮지 않는다.
export function createAppRoot(host = globalThis.spinon, refresh = false, sourceAttribute = null) {
  const read = (kind, id, index = 0, name = '') => host.__internal.readDocument(kind, id, index, name);
  function child(parent, tag) {
    const count = read(3, parent).value;
    for (let i = 0; i < count; ++i) {
      const id = read(4, parent, i).value;
      if (read(1, id).text.toLowerCase() === tag) return id;
    }
    throw new TypeError('앱 문서에 필요한 요소가 없습니다 ' + tag);
  }
  const id = child(child(child(0, 'html'), 'body'), 'main');
  if (read(7, id, 0, 'id').text !== 'app' || read(3, id).value !== 0) {
    throw new TypeError('앱에는 비어 있는 main#app 요소가 필요합니다');
  }
  return createRoot(host, id, refresh, sourceAttribute);
}

export function createDocumentRoot(host = globalThis.spinon) {
  return createRoot(host, 0);
}

function createRoot(host, id, refresh = false, sourceAttribute = null) {
  const commit = host.__internal.claimRenderer();
  const allocate = () => host.__internal.readDocument(8, 0, 0, '').value;
  const container = { id, children: [], attrs: new Map() };
  const context = {};
  let current = new Map();
  let handlers = new Map();
  let priority = NoEventPriority;
  let error = null;
  let revision = null;
  let commits = 0;
  function fail(reason) { error ??= reason instanceof Error ? reason : new Error(String(reason)); }
  function publish() {
    if (error) return;
    try {
      const { next, handlers: updated, ops } = prepare(container, current, allocate);
      if (ops.length) {
        const receipt = commit(ops);
        revision = [String(receipt.documentRevision), String(receipt.renderTreeRevision)];
        commits++;
      }
      current = next;
      handlers = updated;
    } catch (cause) { fail(cause); }
  }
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
  host.onEvent((id, value, height) => {
    if (error) return;
    if (id === 0) {
      if (!Number.isFinite(value) || value < 0 || !Number.isFinite(height) || height <= 0) return;
      const listeners = [...handlers.values()].filter(handler => handler.viewport);
      if (listeners.length) renderer.flushSyncFromReconciler(() => {
        for (const { viewport } of listeners) viewport(value, height);
      });
      if (error) throw error;
      return;
    }
    const handler = handlers.get(id);
    if (!handler) return;
    const { click, change } = handler;
    if (value === undefined && click) renderer.flushSyncFromReconciler(() => click());
    if (typeof value === 'string' && change) {
      const target = {value};
      renderer.flushSyncFromReconciler(() => change({target, currentTarget:target}));
    }
    if (error) throw error;
  });
  function render(element) {
    if (error) throw error;
    renderer.updateContainerSync(element, root, null, null);
    renderer.flushSyncWork();
    if (error) throw error;
  }
  return {
    render,
    unmount() { render(null); },
    inspect: () => ({ commits, revision: revision?.slice(), targets: [...handlers.keys()].filter(id => !handlers.get(id).viewport), failed: !!error }),
  };
}
