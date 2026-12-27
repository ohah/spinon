import reconciler from 'react-reconciler';
import { ConcurrentRoot, DefaultEventPriority, NoEventPriority } from 'react-reconciler/constants';

const html = 'http://www.w3.org/1999/xhtml';
const nextId = () => spinon.__internal.readDocument(8, 0, 0, '').value;

function button(type, props) {
  if (type !== 'button' || !['string', 'number'].includes(typeof props.children) ||
      (props.onClick != null && typeof props.onClick !== 'function') ||
      Object.keys(props).some(key => !['children', 'onClick'].includes(key))) {
    throw new TypeError('문자 또는 숫자와 onClick만 받는 버튼이 필요합니다');
  }
  return { text: String(props.children), click: props.onClick ?? null };
}

// 문서 루트 한 개의 소유권은 세션이 끝날 때까지 유지한다.
// 커밋 중에는 게시한 핸들러와 다음 React 상태를 별도로 보관한다.
export function createButtonRoot() {
  const commit = spinon.__internal.claimRenderer();
  const container = { child: null };
  const context = {};
  let active = null;
  let failed = false;
  let priority = NoEventPriority;
  let revision = null;
  let commits = 0;
  let lastDelivery = null;
  function fail(error) {
    failed = true;
    active = null;
    container.child = null;
    throw error;
  }

  function publish() {
    if (failed) return;
    const child = container.child;
    const same = active !== null && child === active.instance;
    const ops = [];
    let next = null;
    if (active && !same) ops.push({ type: 'remove', parent: 0, node: active.id });
    if (child) {
      const id = same ? active.id : nextId();
      const textId = same ? active.textId : nextId();
      if (!same) {
        ops.push(
          { type: 'createElement', id, namespace: html, name: 'button' },
          { type: 'createText', id: textId, data: child.text },
          { type: 'append', parent: id, node: textId },
          { type: 'append', parent: 0, node: id },
        );
      } else if (active.text !== child.text) {
        ops.push({ type: 'setText', node: textId, data: child.text });
      }
      next = { id, textId, instance: child, text: child.text, click: child.click };
    }
    if (ops.length) {
      const receipt = commit(ops);
      revision = [String(receipt.documentRevision), String(receipt.renderTreeRevision)];
    }
    active = next;
    commits++;
  }

  const renderer = reconciler({
    isPrimaryRenderer: true,
    supportsMutation: true,
    getRootHostContext: () => context,
    getChildHostContext: () => context,
    getPublicInstance: () => null,
    prepareForCommit: () => null,
    resetAfterCommit() {
      try { publish(); } catch (error) { fail(error); }
    },
    shouldSetTextContent: () => true,
    createInstance: button,
    commitUpdate(instance, type, previous, props) {
      try { Object.assign(instance, button(type, props)); } catch (error) { fail(error); }
    },
    appendChildToContainer(parent, child) {
      if (parent.child) fail(new Error('두 번째 버튼은 허용하지 않습니다'));
      parent.child = child;
    },
    removeChildFromContainer(parent, child) {
      if (parent.child !== child) fail(new Error('버튼이 현재 루트와 다릅니다'));
      parent.child = null;
    },
    clearContainer(parent) { parent.child = null; },
    finalizeInitialChildren: () => false,
    maySuspendCommit: () => false,
    shouldAttemptEagerTransition: () => false,
    // 현재 모바일 입력에는 브라우저의 window.event가 없다. React DOM과 같은 부재 값을 쓴다.
    ...(process.env.NODE_ENV === 'development' ? {
      resolveEventTimeStamp: () => -1.1,
      resolveEventType: () => null,
      trackSchedulerEvent() {},
    } : {}),
    detachDeletedInstance() {},
    setCurrentUpdatePriority(next) { priority = next; },
    getCurrentUpdatePriority: () => priority,
    resolveUpdatePriority: () => priority || DefaultEventPriority,
    scheduleTimeout: setTimeout,
    cancelTimeout: clearTimeout,
    noTimeout: -1,
  });
  const root = renderer.createContainer(container, ConcurrentRoot, null, false, null, '', fail, fail, fail, null);

  // 프레임·좌표 판정이 끝났다고 가정한 내부 노드 입력이다.
  spinon.onEvent(id => {
    if (failed) { lastDelivery = 'commit_failed'; return; }
    if (!active || id !== active.id) { lastDelivery = 'target_detached'; return; }
    const click = active.click;
    if (!click) { lastDelivery = 'handler_missing'; return; }
    try {
      click();
      lastDelivery = 'called';
    } catch (error) {
      lastDelivery = 'callback_exception';
      throw error;
    }
  });
  function render(element) {
    if (failed) throw new Error('실패한 루트는 세션을 새로 만들어야 합니다');
    renderer.updateContainer(element, root, null, null);
  }
  return {
    render,
    unmount() { render(null); },
    inspect() {
      return { target: active?.id ?? null, failed, commits, revision: revision?.slice(), lastDelivery };
    },
  };
}
