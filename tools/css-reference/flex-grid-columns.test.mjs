import assert from 'node:assert/strict';
import { checkGridPng } from './flex-grid-png-checks.mjs';

function checkSizes(reference) {
  const { narrow, wide } = reference;
  for (const [data, width, labelWidth, lines] of [[narrow, 128, 24, 2], [wide, 224, 120, 1]]) {
    assert.equal(data.frames[6][2], width);
    assert.deepEqual(data.frames[8].slice(2), [labelWidth, lines * 24]);
    assert.deepEqual(data.frames[32], [16, 602, 304, 6]);
  }
  assert.deepEqual(narrow.tracks.slice(0, 5),
    ['40px 80px', '96px 24px', '96px 24px', '88px 32px', '72px 48px']);
  assert.equal(wide.tracks[4], '108px 108px');
  assert.deepEqual(narrow.baselines[8], [164, 188]);
  assert.deepEqual(wide.baselines[8], [164, 164]);
}

checkGridPng('flex-grid-columns', checkSizes);
checkGridPng('flex-grid-columns', checkSizes, true);
