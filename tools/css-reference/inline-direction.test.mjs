import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read } from './flex-grid-width-checks.mjs';
import { cards, cardStyle, cell, scale, scaledCards, step } from './inline-direction-samples.mjs';

test('방향이 다른 요소의 카드가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read('tests/fixtures/css/references/inline-direction.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.deepEqual([cards.length, scaledCards.length], [499, 82]);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
  const phone = JSON.parse(read('tests/fixtures/css/references/inline-direction-2.625.json'));
  assert.equal(phone.scale, scale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards);
});
