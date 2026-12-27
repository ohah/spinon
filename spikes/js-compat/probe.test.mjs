import test from 'node:test';
import assert from 'node:assert/strict';
import { createContext, runInContext } from 'node:vm';
import { artifacts, globals } from './bundle.mjs';
import { samples, verify } from './cases.mjs';

test('전역 참조에 지역 변수와 속성 이름을 포함하지 않는다', () => {
  assert.deepEqual(globals('function run(fetch) { fetch(); return x.performance + typeof y; }'), ['x', 'y']);
});

const chunks = await artifacts();
const rows = samples(chunks);
test('대상별 모듈과 접근 경로를 구분한다', () => {
  assert.equal(rows.size, 15);
  for (const name of ['performance', 'setImmediate', 'MessageChannel', 'clearTimeout', 'setTimeout']) {
    for (const { report } of Object.values(chunks)) assert.ok(report.globals.includes(name));
  }
  for (const name of ['document', 'queueMicrotask', 'navigator', 'FormData']) {
    assert.ok(chunks.web.report.globals.includes(name));
    assert.ok(!chunks.mobile.report.globals.includes(name));
  }
});

for (const [name, [init, check]] of rows) {
  test(name, () => {
    const context = createContext({}, { microtaskMode: 'afterEvaluate' });
    runInContext(init, context, { timeout: 5000 });
    const row = JSON.parse(runInContext('JSON.stringify(' + check + ')', context, { timeout: 5000 }));
    verify(name, row);
    const changed = structuredClone(row);
    if (name === 'engine') changed.order.reverse();
    else if (changed.error) changed.reason = '다른 원인';
    else if (name.startsWith('mobile-')) changed.result[1][1] = 0;
    else changed.calls.splice(3, 1);
    assert.throws(() => verify(name, changed), assert.AssertionError);
  });
}
