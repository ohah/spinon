import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { runInNewContext } from 'node:vm';

// 모바일에 들어가는 코드를 그대로 사용하고 제출 장면의 읽기와 신호만 대체한다.
function session() {
  const path = new URL('../../../native/v8/src/spinon_dom_observers.inc', import.meta.url);
  const source = readFileSync(path, 'utf8');
  const body = source.match(/^R"SPINONJS\(([\s\S]+)\)SPINONJS"\s*$/)[1];
  const tasks = [];
  const context = {
    schedule: task => tasks.push(task),
    fail: name => { throw Object.assign(Error(name), { name }); },
    constructionKey: {}, queueMicrotask, toDOMString: String,
    requireNodeType: value => assert.equal(value.nodeType, 1),
    layoutFor: ({ width }) => ({
      stamp: 'same', display: 'block', scale: 1, viewport: [320,240],
      rect: [0, 0, width + 4, 20], content: [0, 0, width, 16],
    }),
    DOMRectReadOnly: class {
      constructor(x=0, y=0, width=0, height=0) {
        Object.assign(this, { x, y, width, height, left: x, top: y, right: x + width, bottom: y + height });
      }
    },
  };
  const frame = runInNewContext(body + '\ninstallObservers(()=>{},schedule)', context);
  const targets = [{ nodeType: 1, id: 'a', width: 72 }, { nodeType: 1, id: 'b', width: 44 }];
  return { frame, Observer: context.ResizeObserver, Intersection: context.IntersectionObserver, targets, tasks };
}

test('앞선 크기 콜백에서 해제하거나 교체한 등록은 같은 묶음에서 빠진다', () => {
  const { frame, Observer, targets: [a, b] } = session();
  const cases = [
    [o => o.unobserve(a), ['b'], []],
    [o => o.unobserve(b), ['a'], []],
    [o => o.disconnect(), [], []],
    [o => { o.disconnect(); o.observe(a); }, [], ['a']],
    [o => { o.unobserve(a); o.observe(a); }, ['b'], ['a']],
    [o => o.observe(a, { box: 'border-box' }), ['b'], ['a']],
    [o => o.observe(a), ['a', 'b'], []],
  ];
  const groups = cases.map(([modify, first, next]) => {
    const logs = [];
    const early = new Observer(() => { early.disconnect(); modify(late); });
    const late = new Observer(entries => logs.push(Array.from(entries, e => e.target.id)));
    late.observe(a);
    late.observe(b);
    early.observe(a);
    return { logs, first, next };
  });
  for (const step of ['first', 'next']) {
    frame(1);
    for (const group of groups) {
      assert.deepEqual(group.logs.splice(0), group[step].length ? [group[step]] : []);
    }
  }
  frame(2);
  for (const group of groups) assert.deepEqual(group.logs, []);
});

test('관찰 상자를 바꾼 대상은 뒤로 가며 같은 상자로 중복 등록하면 순서를 유지한다', () => {
  const { frame, Observer, targets: [a, b] } = session();
  const calls = [];
  const observer = new Observer(entries => calls.push(Array.from(entries, e => e.target.id)));
  observer.observe(a);
  observer.observe(b);
  frame(1);
  observer.observe(a, { box: 'border-box' });
  a.width = 50;
  b.width = 56;
  frame(2);
  observer.observe(b);
  a.width = 78;
  b.width = 50;
  frame(3);
  assert.deepEqual(calls, [['a', 'b'], ['b', 'a'], ['b', 'a']]);
});

test('512개 등록을 채운 뒤 상자를 바꿔도 등록 한도와 해제 수가 맞는다', () => {
  const { frame, Observer } = session();
  const calls = [];
  const watch = new Observer(entries => calls.push(entries.map(e => e.target)));
  const boxes = Array.from({ length: 513 }, (_, id) => ({ nodeType: 1, id, width: 40 }));
  for (const box of boxes.slice(0, 512)) watch.observe(box);
  frame(1);
  watch.observe(boxes[0], { box: 'border-box' });
  assert.throws(() => watch.observe(boxes[512]), { name: 'QuotaExceededError' });
  watch.unobserve(boxes[1]);
  watch.observe(boxes[512]);
  frame(2);
  assert.equal(calls[0].length, 512);
  assert.deepEqual(Array.from(calls[1]), [boxes[0], boxes[512]]);
  watch.disconnect();
  for (const box of boxes.slice(1)) watch.observe(box);
  assert.throws(() => watch.observe(boxes[0]), { name: 'QuotaExceededError' });
});

test('크기 콜백이 교차 관찰을 중단해도 대기 중인 교차 항목은 따로 남는다', () => {
  const { frame, Observer, Intersection, targets: [a, b], tasks } = session();
  const delivered = [];
  const queued = new Intersection(entries => delivered.push(...entries));
  const drained = new Intersection(entries => delivered.push(...entries));
  const resizer = new Observer(() => {
    queued.disconnect();
    drained.unobserve(b);
  });
  resizer.observe(a);
  queued.observe(a);
  drained.observe(b);
  frame(1);
  assert.equal(tasks.length, 1);
  assert.equal(delivered.length, 0);
  const [record] = drained.takeRecords();
  assert.equal(record.target, b);
  assert.equal(record.isIntersecting, true);
  tasks.shift()();
  assert.equal(delivered.length, 1);
  assert.equal(delivered[0].target, a);
  frame(2);
  assert.equal(tasks.length, 0);
});
