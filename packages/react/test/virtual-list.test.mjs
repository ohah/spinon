import assert from 'node:assert/strict';
import test from 'node:test';
import { rowOffsets, visibleRows } from '../src/virtual-list.mjs';

test('높이가 다른 1만 개 행에서 순차 합산한 범위와 이진 탐색 결과가 일치한다', () => {
  let seed = 7387;
  const next = () => seed = (seed * 16807) % 2147483647;
  const heights = Array.from({length: 10000}, () => next() % 128 + 1);
  for (const data of [heights, heights.slice(0, 2), [12], []]) {
    const offsets = rowOffsets(data);
    const total = data.reduce((a,b) => a + b, 0);
    for (let i = 0; i < 220; i++) {
      const h = 1 + next() % 1200;
      const top = [0, -5, total - h, total + 6, next() % (total + 1) + .125, offsets[next() % offsets.length]][i % 6];
      const y = Math.max(0, Math.min(top, total - h));
      const extra = next() % 5;
      let start = 0, end = 0, pos = 0;
      for (const size of data) {
        if (pos < y + h) end++;
        pos += size;
        if (pos <= y) start++;
      }
      start = Math.max(0,start-extra);
      end = Math.min(data.length,end+extra);
      const sum = values => values.reduce((a,b) => a + b, 0);
      assert.deepEqual(visibleRows(offsets,top,h,extra),{
        start, end, before:sum(data.slice(0,start)), after:sum(data.slice(end)),
      });
    }
  }
  assert.deepEqual(visibleRows([0,10,25,32],10,15,0),{start:1,end:2,before:10,after:7});
});

test('부정확한 행·전체 높이와 음수 여유 행은 거절한다', () => {
  for (const bad of [[0],[-1],[1.5],[NaN],[Infinity],[16_777_215,1],['5']]) {
    assert.throws(()=>rowOffsets(bad),RangeError);
  }
  assert.throws(()=>visibleRows([0,5],0,5,-1),RangeError);
});
