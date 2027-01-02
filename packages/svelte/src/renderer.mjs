import { createRenderer } from 'svelte/renderer';
import { attributes, insert, remove } from '@spinon/renderer';

const transitions = new Map(['Run','Start','End','Cancel']
  .map(phase => ['transition' + phase.toLowerCase(),'onTransition' + phase]));
const handlerNames = new Set(['children','className','onChange','onClick','onFocus','onBlur','onViewportChange',
  ...transitions.values()]);

function node(kind, type, text) {
  return {kind, type, text, parent:null, children:[], props:Object.create(null), listeners:new Map()};
}

// 컴파일러가 만든 임시 조각은 문서에 붙일 때까지 변경을 예약하지 않는다.
function dirty(child) {
  let root = child;
  while (root.parent) root = root.parent;
  root.schedule?.();
}

function detach(child) {
  if (!child.parent) return;
  dirty(child);
  remove(child.parent,child);
  child.parent = null;
}

function attach(parent, child, anchor) {
  if (anchor && anchor.parent !== parent) throw new TypeError('잘못된 삽입 위치');
  if (child === anchor) return;
  for (let p = parent; p; p = p.parent) {
    if (p === child) throw new TypeError('순환하는 노드');
  }
  if (child.kind === 'fragment') {
    for (const item of child.children.slice()) attach(parent,item,anchor);
    return;
  }
  detach(child);
  insert(parent,child,anchor);
  child.parent = parent;
  dirty(parent);
}

function listener(node, name) {
  const list = node.listeners.get(name);
  if (!list?.size) return null;
  const handlers = [...list];
  return (...args) => { for (const fn of handlers) fn(...args); };
}

export function project(node) {
  if (node.kind === 'text') return node;
  const children = node.children.filter(child => child.kind !== 'comment' &&
    !(child.kind === 'text' && child.text === ''));
  if (node.kind === 'fragment') return {children};
  const props = Object.create(null);
  for (const [key,value] of Object.entries(node.props)) {
    if (handlerNames.has(key)) {
      throw new TypeError('지원하지 않는 Svelte 속성 ' + key);
    }
    if (key === 'style') {
      // Svelte의 style: 지시자는 직렬화된 문자열로 온다. 값에서 생긴 추가 선언을 구별할 수 없어 한 개만 받는다.
      const match = typeof value === 'string' && value.length <= 104 &&
        /^(--[A-Za-z_][A-Za-z0-9_-]{0,62}): *([^;:\s]{1,32});?$/.exec(value);
      if (!match) throw new TypeError('Svelte style에는 CSS 변수 한 개가 필요합니다');
      props.style = { [match[1]]: match[2] };
    } else if (key === 'class') props.className = value;
    else if ((key === 'disabled' || key === 'readonly' || key === 'required') && value === '') props[key] = true;
    else props[key] = value;
  }
  if (children.length) props.children = true;
  if (node.listeners.has('focus')) props.onFocus = listener(node,'focus');
  if (node.listeners.has('blur')) props.onBlur = listener(node,'blur');
  if (node.listeners.has('input')) props.onChange = listener(node,'input');
  if (node.listeners.has('click')) props.onClick = listener(node,'click');
  for (const [type,name] of transitions) if (node.listeners.has(type)) props[name] = listener(node,type);
  return {type:node.type, children, ...attributes(node.type, props)};
}

export default createRenderer({
  createFragment: () => node('fragment'),
  createComment: text => node('comment','#comment',text),
  createText: text => node('text','#text',text),
  createElement(type) {
    if (type.startsWith('#')) throw new TypeError('요소 이름 오류');
    return node('element',type);
  },
  getNodeType: item => item.kind,
  getText: item => item.text,
  getAttribute: (item,key) => item.props[key] ?? null,
  hasAttribute: (item,key) => Object.hasOwn(item.props,key),
  setAttribute(item,key,value) { item.props[key] = value; dirty(item); },
  removeAttribute(item,key) { delete item.props[key]; dirty(item); },
  setText(item,text) { item.text = String(text); dirty(item); },
  getParent: item => item.parent,
  getFirstChild: item => item.children[0] ?? null,
  getLastChild: item => item.children.at(-1) ?? null,
  getNextSibling(item) {
    const list = item.parent?.children;
    return list?.[list.indexOf(item)+1] ?? null;
  },
  insert:attach,
  remove:detach,
  addEventListener(item,type,handler,options) {
    if (typeof handler !== 'function' || options?.capture || options?.once ||
        !(type === 'click' && ['a','button'].includes(item.type) || ['input','focus','blur'].includes(type) && item.type === 'input' ||
          transitions.has(type))) {
      throw new TypeError('지원하지 않는 이벤트 ' + item.type + '.' + type);
    }
    if (!item.listeners.has(type)) item.listeners.set(type,new Set());
    item.listeners.get(type).add(handler);
    dirty(item);
  },
  removeEventListener(item,type,handler) {
    const list = item.listeners.get(type);
    if (list?.delete(handler)) {
      if (!list.size) item.listeners.delete(type);
      dirty(item);
    }
  },
});
