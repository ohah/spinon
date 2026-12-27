import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { artifacts } from './bundle.mjs';
import { samples, verify } from './cases.mjs';

const chunks = await artifacts();
const expected = Object.fromEntries(Object.entries(chunks).map(([name, chunk]) => [name, chunk.report]));
const keys = [...samples(chunks).keys()].sort();
const data = {};
for (const target of ['node', 'web', 'ios', 'android']) {
  const report = JSON.parse(readFileSync(join(process.argv[2], target + '.json'), 'utf8'));
  assert.equal(report.target, target);
  assert.deepEqual(report.bundles, expected);
  data[target] = report;
  if (target === 'web') {
    const { first, next, remainingNodes, posts, engine } = report.browser;
    assert.deepEqual([first, next, remainingNodes], ['0', '1', 0]);
    assert.ok(posts > 0);
    verify('engine', engine);
    assert.equal(engine.types.Intl, 'object');
  } else {
    assert.deepEqual(Object.keys(report.rows).sort(), keys);
    for (const [name, row] of Object.entries(report.rows)) verify(name, row);
    if (target !== 'node') {
      assert.equal(report.runtime.v8, '15.6.0 (candidate)');
      assert.equal(report.rows.engine.types.Intl, 'undefined');
    }
  }
}
for (const key of keys) {
  assert.deepEqual(data.ios.rows[key], data.android.rows[key]);
  if (key !== 'engine') assert.deepEqual(data.ios.rows[key], data.node.rows[key]);
}
console.log('세 번들의 모듈·해시·전역 참조, 웹 대조군과 모바일 양쪽 15개 사례 일치');
