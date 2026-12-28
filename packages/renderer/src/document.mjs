const html = 'http://www.w3.org/1999/xhtml';
const fields = new Map([
  ['div', []], ['button', ['disabled']], ['span', []], ['input', ['type', 'value', 'disabled', 'placeholder']],
  ['img', ['src', 'alt']], ['p', []], ['a', ['href']], ['ul', []], ['li', []],
]);

export function attributes(type, props, sourceAttribute) {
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

export function remove(parent, child) {
  const i = parent.children.indexOf(child);
  if (i < 0) throw new Error('부모에 없는 자식입니다');
  parent.children.splice(i, 1);
}

export function insert(parent, child, before = null) {
  if (before === child) return;
  if (parent.children.includes(child)) remove(parent, child);
  const i = before === null ? parent.children.length : parent.children.indexOf(before);
  if (i < 0) throw new Error('기준 노드가 없습니다');
  parent.children.splice(i, 0, child);
}

// 같은 렌더러 인스턴스는 이동해도 문서 ID를 보존한다. 이전 묶음의 자식과 속성은 복사본으로 읽는다.
function prepare(container, previous, allocate, project) {
  const roots = project(container).children;
  if (roots.length > 1 || roots[0]?.type === '#text') {
    throw new TypeError('문서에는 루트 요소 하나만 허용됩니다');
  }
  const next = new Map();
  const handlers = new Map();
  const ops = [];
  function visit(instance) {
    const old = previous.get(instance);
    const { type, text, attrs, click, change, viewport, children } =
      instance === container ? { ...instance, children: roots } : project(instance);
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
export function appId(host) {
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
  return id;
}

// Rust가 명령을 승인한 뒤에만 새 이벤트 대상과 문서 번호를 공개한다.
export function createPublisher(host, id, project = node => node) {
  const commit = host.__internal.claimRenderer();
  const allocate = () => host.__internal.readDocument(8, 0, 0, '').value;
  const container = { id, children: [], attrs: new Map() };
  let current = new Map();
  let handlers = new Map();
  let error = null;
  let revision = null;
  let commits = 0;
  function fail(reason) { error ??= reason instanceof Error ? reason : new Error(String(reason)); }
  function publish() {
    if (error) return;
    try {
      const { next, handlers: updated, ops } = prepare(container, current, allocate, project);
      if (ops.length) {
        const receipt = commit(ops);
        revision = [String(receipt.documentRevision), String(receipt.renderTreeRevision)];
        commits++;
      }
      current = next;
      handlers = updated;
    } catch (cause) { fail(cause); }
  }
  return {
    container, fail, publish,
    check() { if (error) throw error; },
    get failed() { return !!error; },
    get handlers() { return handlers; },
    inspect: () => ({ commits, revision: revision?.slice(), targets: [...handlers.keys()].filter(id => !handlers.get(id).viewport), failed: !!error }),
  };
}
