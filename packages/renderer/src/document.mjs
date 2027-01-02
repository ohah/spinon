const html = 'http://www.w3.org/1999/xhtml';
const fields = new Map([
  ['div', ['dir']], ['button', ['disabled', 'name']], ['span', []], ['input', ['type', 'value', 'disabled', 'required', 'placeholder', 'name']],
  ['img', ['src', 'alt', 'width', 'height']], ['p', ['dir']], ['a', ['href', 'rel']], ['ul', []], ['li', []],
]);

// 전환 이벤트는 올라오면서 조상의 처리기에도 전달되므로 모든 요소에서 받는다.
const transitionEvents = new Map(['Run', 'Start', 'End', 'Cancel']
  .map(phase => ['onTransition' + phase, 'transition' + phase.toLowerCase()]));

// 문법을 제한해 변수 값이 다른 선언을 만들지 못하도록 한다. 계산은 Stylo가 맡는다.
const variableName = /^--[A-Za-z_][A-Za-z0-9_-]{0,62}$/;
const reserved = /^--(?:ebkit-|xt-decoration-skip-ink$|shyph$)/i;
const numericToken = /^-?(?:\d+(?:\.\d+)?|\.\d+)(?:px|em|rem|%)?$/;
const opaqueColor = /^#[\da-f]{6}$/i;

function inlineStyle(type, value) {
  if (typeof value !== 'object' || Array.isArray(value)) {
    throw new TypeError('style은 CSS 변수를 담은 객체여야 합니다');
  }
  const keys = Object.keys(value);
  if (keys.length > 64) throw new TypeError('style은 64개 항목까지 받습니다');
  const declarations = [];
  for (const name of keys) {
    const token = value[name];
    if (name === 'height' && type === 'div') {
      if (!Number.isSafeInteger(token) || token < 0 || token > 16_777_215) {
        throw new TypeError('div에는 0 이상인 정수 높이가 필요합니다');
      }
      declarations.push('height:' + token + 'px');
      continue;
    }
    if (!variableName.test(name) || reserved.test(name)) {
      throw new TypeError('style에는 CSS 변수와 div의 정수 높이만 사용할 수 있습니다');
    }
    if (token == null || token === '') continue;
    if (typeof token === 'number') {
      if (!Number.isFinite(token) || Math.abs(token) > 16_777_215) {
        throw new TypeError('CSS 변수의 숫자 범위를 확인하세요');
      }
    } else if (typeof token !== 'string' || token.length > 32 ||
        !(opaqueColor.test(token) || (numericToken.test(token) && Math.abs(parseFloat(token)) <= 16_777_215))) {
      throw new TypeError('CSS 변수는 숫자, px·em·rem·% 단위 또는 여섯 자리 색만 받습니다');
    }
    declarations.push(name + ':' + token);
  }
  return declarations.join(';');
}

export function attributes(type, props, sourceAttribute) {
  const allowed = fields.get(type);
  if (!allowed) throw new TypeError('지원하지 않는 요소 ' + type);
  if ((type === 'img' || type === 'input') && props.children != null) {
    throw new TypeError(type + '에는 자식을 넣을 수 없습니다');
  }
  const attrs = new Map();
  let click = null;
  let change = null;
  let focus = null;
  let blur = null;
  let readOnly;
  let viewport = null;
  let transitions = null;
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
    if (type === 'div' && key === 'data-spinon-local-page') {
      if (typeof value !== 'string' || value.length > 16384 || props.children != null) {
        throw new TypeError('LocalWebView는 자식이 없는 전용 영역을 사용합니다');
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
    if (transitionEvents.has(key)) {
      if (value == null) continue;
      if (typeof value !== 'function') throw new TypeError(key + '는 함수여야 합니다');
      (transitions ??= new Map()).set(transitionEvents.get(key), value);
      continue;
    }
    if (key === 'style') {
      if (value == null) continue;
      const style = inlineStyle(type, value);
      if (style) attrs.set(key, style);
      continue;
    }
    if (type === 'input' && (key === 'readOnly' || key === 'readonly')) {
      if (value == null) continue;
      if (readOnly !== undefined || typeof value !== 'boolean') {
        throw new TypeError('readOnly에는 불리언 하나가 필요합니다');
      }
      readOnly = value;
      if (value) attrs.set('readonly', '');
      continue;
    }
    if (type === 'input' && (key === 'maxLength' || key === 'maxlength')) {
      if (value == null) continue;
      const valid = typeof value === 'number' ? Number.isInteger(value) && value >= 0 :
        typeof value === 'string' && /^[0-9]+$/.test(value);
      if (attrs.has('maxlength') || !valid || Number(value) > 0x7fffffff) {
        throw new TypeError('maxlength에는 0부터 2147483647까지의 정수 하나가 필요합니다');
      }
      attrs.set('maxlength', String(value));
      continue;
    }
    if (type === 'input' && (key === 'inputMode' || key === 'inputmode')) {
      if (value == null) continue;
      if (attrs.has('inputmode') || typeof value !== 'string' ||
          !/^(text|numeric|decimal|tel|email|url|search)$/i.test(value)) {
        throw new TypeError('inputmode에는 지원하는 키보드 힌트 하나가 필요합니다');
      }
      // 속성 원문은 유지하고 OS 편집기로 전달할 때 소문자로 해석한다.
      attrs.set('inputmode', value);
      continue;
    }
    if (type === 'input' && (key === 'enterKeyHint' || key === 'enterkeyhint')) {
      if (value == null) continue;
      if (attrs.has('enterkeyhint') || typeof value !== 'string' ||
          !/^(enter|done|go|next|previous|search|send)$/i.test(value)) {
        throw new TypeError('enterkeyhint에는 지원하는 Enter 키 힌트 하나가 필요합니다');
      }
      attrs.set('enterkeyhint', value);
      continue;
    }
    if (type === 'input' && (key === 'onFocus' || key === 'onBlur')) {
      if (value != null && typeof value !== 'function') throw new TypeError(key + '는 함수여야 합니다');
      if (key === 'onFocus') focus = value ?? null;
      else blur = value ?? null;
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
    // 전용 속성은 위의 플랫폼·도구별 검증을 통과해야 한다.
    const userData = key.length <= 1024 && /^data-[a-z0-9_.:-]+$/.test(key) &&
      !key.startsWith('data-spinon-');
    if (!userData && key !== 'id' && key !== 'className' && key !== 'aria-label' &&
        key !== 'aria-labelledby' && !allowed.includes(key)) {
      throw new TypeError('지원하지 않는 속성 ' + type + '.' + key);
    }
    if (value == null) continue;
    if (type === 'img' && (key === 'width' || key === 'height') && Number.isFinite(value)) {
      attrs.set(key, String(value));
    } else if (key === 'disabled' || key === 'required') {
      if (typeof value !== 'boolean') throw new TypeError(key + '는 불리언이어야 합니다');
      if (value) attrs.set(key, '');
    } else {
      if (typeof value !== 'string') throw new TypeError(key + '에는 문자열이 필요합니다');
      if (key === 'dir' && !/^(ltr|rtl)$/i.test(value)) {
        throw new TypeError('문단 방향은 ltr 또는 rtl이어야 합니다');
      }
      attrs.set(key === 'className' ? 'class' : key, value);
    }
  }
  const disabled = attrs.has('disabled');
  return {
    attrs, viewport, transitions, click: disabled ? null : click, change: readOnly || disabled ? null : change,
    focus: disabled ? null : focus, blur: disabled ? null : blur,
  };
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
  let localPages = 0;
  function visit(instance) {
    const old = previous.get(instance);
    const { type, text, attrs, click, change, focus, blur, viewport, transitions, children } =
      instance === container ? { ...instance, children: roots } : project(instance);
    const id = instance === container ? container.id : old?.id ?? allocate();
    next.set(instance, { id, text, attrs, children: children.slice() });
    if (type === '#text') {
      if (!old) ops.push({ type: 'createText', id, data: text });
      else if (old.text !== text) ops.push({ type: 'setText', node: id, data: text });
      return;
    }
    if (!old && instance !== container) ops.push({ type: 'createElement', id, name: type, namespace: html });
    if (attrs.has('data-spinon-local-page') && ++localPages > 1) {
      throw new TypeError('한 화면에 LocalWebView 하나만 사용할 수 있습니다');
    }
    for (const name of old?.attrs.keys() ?? []) {
      if (!attrs.has(name)) ops.push({ type: 'removeAttribute', node: id, name });
    }
    for (const [name, value] of attrs) {
      if (old?.attrs.get(name) !== value) ops.push({ type: 'setAttribute', node: id, name, value });
    }
    if (click || change || focus || blur || viewport || transitions) {
      handlers.set(id, {click, change, focus, blur, viewport, transitions});
    }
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
    inspect() {
      const targets = [...handlers].filter(([, { click, change, focus, blur }]) => click || change || focus || blur);
      return { commits, revision: revision?.slice(), targets: targets.map(([id]) => id), failed: !!error };
    },
  };
}
