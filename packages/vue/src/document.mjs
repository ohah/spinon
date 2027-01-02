import { createRenderer, nextTick, queuePostFlushCb } from '@vue/runtime-core';
import { appId, attributes, createPublisher, insert, remove } from '@spinon/renderer';

// 템플릿의 @transitionend는 onTransitionend로 온다. 웹의 Vue처럼 다른 대소문자는 이 이벤트로 보지 않는다.
const transitions = new Map(['Run', 'Start', 'End', 'Cancel']
  .map(phase => ['onTransition' + phase.toLowerCase(), 'onTransition' + phase]));

// Vue의 주석과 Fragment 경계는 이동 기준으로만 보관한다.
function visible(node) {
  const children = node.children.filter(child =>
    child.type !== '#comment' && !(child.type === '#text' && child.text === ''));
  if (node.props) {
    const props = Object.create(null);
    for (const [key, value] of Object.entries(node.props)) {
      if (key === 'class') props.className = value;
      else if ((key === 'disabled' || key === 'readonly' || key === 'required') && value === '') props[key] = true;
      else if (key === 'onInput' && node.type === 'input') props.onChange = value;
      else if (transitions.has(key)) props[transitions.get(key)] = value;
      else if (key === 'className' || key.startsWith('onTransition') || key === 'onChange' || key === 'children') {
        throw new TypeError('지원하지 않는 Vue 속성 ' + key);
      } else props[key] = value;
    }
    if (children.length) props.children = true;
    return { type: node.type, children, ...attributes(node.type, props) };
  }
  return node.type === '#text' ? node : { children };
}

function node(type, text, props) {
  return { type, text, props, parent: null, children: [] };
}

function detach(child) {
  if (child.parent) remove(child.parent, child);
  child.parent = null;
}

function createRoot(host, id) {
  const publisher = createPublisher(host, id, visible);
  const { container, publish, check, fail } = publisher;
  let app;
  // 같은 반응형 갱신의 마지막 상태만 Rust 문서로 내보낸다.
  function changed() { queuePostFlushCb(publish); }
  const renderer = createRenderer({
    createElement(type, namespace, custom) {
      if (namespace || custom || type.startsWith('#')) throw new TypeError('지원하지 않는 요소 ' + type);
      return node(type, null, Object.create(null));
    },
    createText: text => node('#text', text),
    createComment: text => node('#comment', text),
    parentNode: child => child.parent,
    nextSibling(child) {
      const siblings = child.parent?.children;
      return siblings?.[siblings.indexOf(child) + 1] ?? null;
    },
    insert(child, parent, before) {
      if (child === before) return;
      detach(child);
      insert(parent, child, before);
      child.parent = parent;
      changed();
    },
    remove(child) { detach(child); changed(); },
    setText(child, text) { child.text = text; changed(); },
    setElementText(parent, text) {
      for (const item of parent.children) item.parent = null;
      parent.children.length = 0;
      if (text !== '') {
        const child = node('#text', text);
        child.parent = parent;
        parent.children.push(child);
      }
      changed();
    },
    patchProp(element, key, previous, value) {
      if (value == null) delete element.props[key];
      else element.props[key] = value;
      changed();
    },
  });
  host.onEvent((id, value, height, event) => {
    if (publisher.failed || !app) return;
    const { handlers } = publisher;
    if (id === 0) {
      if (!Number.isFinite(value) || value < 0 || !Number.isFinite(height) || height <= 0) return;
      for (const { viewport } of handlers.values()) viewport?.(value, height);
      return;
    }
    const handler = handlers.get(id);
    if (event?.type?.startsWith('transition')) {
      handler?.transitions?.get(event.type)?.(event);
    } else if (event?.type === 'focus' || event?.type === 'blur') {
      handler?.[event.type]?.(event);
    } else if (value === undefined && handler?.click) {
      if (event === undefined) handler.click();
      else handler.click(event);
    } else if (typeof value === 'string' && handler?.change) {
      const target = { value };
      handler.change(event ?? { target, currentTarget: target });
    }
  });
  return {
    mount(component, props) {
      check();
      if (app) throw new Error('이미 마운트된 문서입니다');
      app = renderer.createApp(component, props);
      app.config.errorHandler = fail;
      try { app.mount(container); } catch (error) { fail(error); }
      check();
    },
    unmount() {
      check();
      if (!app) return;
      try { app.unmount(); } catch (error) { fail(error); }
      app = null;
      check();
    },
    async flush() { await nextTick(); check(); },
    inspect: publisher.inspect,
  };
}

export function createDocumentRoot(host = globalThis.spinon) {
  return createRoot(host, 0);
}

export function createAppRoot(host = globalThis.spinon) {
  return createRoot(host, appId(host));
}
