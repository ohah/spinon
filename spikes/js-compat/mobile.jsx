import reconciler from 'react-reconciler';
import { ConcurrentRoot, DefaultEventPriority, NoEventPriority } from 'react-reconciler/constants';
import { Counter } from './counter.jsx';

// 작업 큐와 commit만 관찰하는 단일 버튼 전용 호스트다.
const container = { child: null };
let priority = NoEventPriority;
const context = {};
const fail = error => { throw error; };
const host = reconciler({
  isPrimaryRenderer: true,
  supportsMutation: true,
  getRootHostContext: () => context,
  getChildHostContext: () => context,
  getPublicInstance: node => node,
  prepareForCommit: () => null,
  resetAfterCommit() {},
  shouldSetTextContent: () => true,
  createInstance: (type, props) => ({ type, props }),
  commitUpdate(node, type, before, after) { node.props = after; },
  appendChildToContainer(parent, child) { parent.child = child; },
  removeChildFromContainer(parent, child) {
    if (parent.child !== child) throw new Error('제거 대상 불일치');
    parent.child = null;
  },
  clearContainer(parent) { parent.child = null; },
  finalizeInitialChildren: () => false,
  maySuspendCommit: () => false,
  shouldAttemptEagerTransition: () => false,
  detachDeletedInstance() {},
  setCurrentUpdatePriority(next) { priority = next; },
  getCurrentUpdatePriority: () => priority,
  resolveUpdatePriority: () => priority || DefaultEventPriority,
  scheduleTimeout: (task, delay) => setTimeout(task, delay),
  cancelTimeout: id => clearTimeout(id),
  noTimeout: -1,
});
const root = host.createContainer(container, ConcurrentRoot, null, false, null, '', fail, fail, fail, null);
globalThis.counter = {
  mount: () => host.updateContainer(<Counter />, root, null, null),
  click: () => container.child.props.onClick(),
  unmount: () => host.updateContainer(null, root, null, null),
  read: () => container.child && [container.child.type, container.child.props.children],
};
