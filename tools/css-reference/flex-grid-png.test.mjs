import assert from 'node:assert/strict';
import { checkGridPng } from './flex-grid-png-checks.mjs';

checkGridPng('flex-grid-png', reference => {
  for (const [data, width, rule] of [[reference.narrow, 48, 602], [reference.wide, 72, 598]]) {
    for (const img of [7, 12]) assert.deepEqual(data.frames[img].slice(2), [width, width * 2 / 3]);
    assert.deepEqual(data.frames[32], [16, rule, 304, 6]);
  }
});
