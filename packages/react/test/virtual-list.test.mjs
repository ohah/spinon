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

test('관찰 결과를 한 묶음으로 반영하고 폭이나 데이터 교체 시 추정값으로 돌아간다', async () => {
  const {measuredRows} = await import('../src/virtual-list.mjs');
  const heights = Object.freeze(Array(10000).fill(80));
  const initial = {heights, offsets:rowOffsets(heights)};
  const changed = measuredRows(initial,null,320,[[2,120],[1,96],[0,72]]);
  assert.deepEqual(changed.offsets.slice(0,5),[0,72,168,288,368]);
  assert.equal(changed.offsets.at(-1),800048);
  assert.equal(measuredRows(initial,changed,320,[[0,72]]),changed);
  const moved = measuredRows(initial,changed,320,[[9998,72],[9999,96]]);
  assert.deepEqual(visibleRows(moved.offsets,800000,168,0),
    {start:9998,end:10000,before:799888,after:0});
  assert.deepEqual(visibleRows(moved.offsets,0,288,0),
    {start:0,end:3,before:0,after:799768});
  for(const updated of [measuredRows(initial,moved,321,[[0,77]]),
    measuredRows({...initial},moved,320,[[0,77]])]) {
    assert.equal(updated.offsets.at(-1),799997);
    assert.deepEqual(updated.heights,heights.with(0,77));
  }
  for(const sample of [[-1,2],[10000,1],[1,0],[1,NaN],[2,12.5],[3,Infinity],[1,16_777_215]]){
    assert.throws(()=>measuredRows(initial,changed,320,[[0,120],sample]),RangeError);
  }
  for(const width of [0,NaN,-1,Infinity]){
    assert.throws(()=>measuredRows(initial,moved,width,[]),RangeError);
  }
  assert.equal(changed.offsets.at(-1),800048);
  assert.equal(initial.offsets.at(-1),800000);
});
