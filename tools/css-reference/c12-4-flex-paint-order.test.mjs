import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { buildScenes } from './capture-c12-4-flex-paint-order.mjs';

const fixtures = new URL('../../tests/fixtures/css/', import.meta.url);

test('Flex 그리기 순서 기준은 현재 입력의 모든 장면을 고정 Chrome에서 측정한 값이다', async () => {
  const bytes = await readFile(new URL('c12/flex-paint-order.json', fixtures));
  const reference = JSON.parse(await readFile(new URL('references/c12-4-flex-paint-order.json', fixtures)));
  assert.equal(reference.browser, 'Chrome/154.0.8037.98');
  assert.equal(reference.inputSha256, createHash('sha256').update(bytes).digest('hex'));
  const expected = {};
  for (const { direction, kinds } of buildScenes(JSON.parse(bytes))) {
    const rows = expected[direction] ??= {};
    rows[kinds.join('+')] = (rows[kinds.join('+')] ?? 0) + 1;
  }
  const actual = Object.fromEntries(Object.entries(reference.topToBottom).map(([direction, rows]) =>
    [direction, Object.fromEntries(Object.entries(rows).map(([key, value]) => {
      const orders = value.split(' ');
      const children = [...key.split('+').keys()].join('');
      for (const order of orders) {
        const [painted, item] = order.split('@');
        assert.equal([...painted].sort().join(''), children, `${direction} ${key}`);
        if (item !== undefined) assert.match(item, /^i[0-2]$/);
      }
      return [key, orders.length];
    }))]));
  assert.deepEqual(actual, expected);
});
