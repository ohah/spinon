import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-percent.json'));
const offsets = [
  [0, 0, 0, 0],
  [0, 0, 16, 3],
  [0, 0, 17, 4],
  [0, 0, 18, 5],
  [0, 0, 143, 103],
  [0, 0, 144, 104],
  [0, 0, 145, 105],
  [0, 0, 160, 107],
  [0, 0, 165, 108],
  [0, 0, 166, 109],
  [0, 0, 167, 110],
  [0, 0, 241, 163],
  [0, 0, 292, 204],
  [0, 0, 293, 205],
  [0, 0, 294, 206],
  [0, 0, 356, 422],
  [0, 0, 241, 0],
  [0, 0, 0, 163],
  [16, 0, 241, 163],
  [0, 10, 241, 163],
  [16, 10, 241, 163],
  [16, 10, 0, 0],
  [0, 0, 294, 206],
  [0, 0, 166, 109],
  [0, 0, 144, 104],
  [0, 0, 0, 0],
  [0, 0, 241, 163],
];
const points = [
  [92, 114],
  [91, 115],
  [92, 115],
  [133, 119],
  [134, 119],
  [163, 134],
  [164, 134],
  [92, 135],
  [179, 142],
  [180, 142],
  [191, 130],
  [192, 130],
  [138, 143],
  [130, 124],
  [131, 124],
  [173, 128],
  [202, 143],
  [203, 143],
  [218, 151],
  [219, 151],
  [230, 143],
  [231, 143],
  [283, 130],
  [284, 130],
  [52, 76],
  [60, 219],
  [60, 220],
  [141, 126],
  [173, 129],
  [113, 120],
  [114, 120],
  [180, 150],
];

test('비대칭 패딩과 두 축의 실제 스크롤 이동량을 고정한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-percent.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.innerSize, [256, 144, 612, 566]);
  assert.deepEqual(reference.states.map((state) => state.offsets), offsets);
  assert.deepEqual(reference.points, points);
});

const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
function expectedFrames([a, b, s, t]) {
  // 중앙 정렬된 정상 위치가 고정 범위를 벗어나면 부모 콘텐츠의 경계까지 이동한다.
  const x = clamp(clamp(258 - s, 92, 114), 131 - s, 385 - s) - a;
  const y = clamp(clamp(224 - t, 115, 120), 124 - t, 320 - t) - b;
  return {
    inner: [26 - a, 74 - b, 260, 148],
    section: [119 - a - s, 118 - b - t, 380, 244],
    sticky: [x, y, 100, 28],
    child: [x, y, 72, 20],
    grandchild: [x + 42, y + 4, 50, 22],
    sibling: [x, y + 20, 88, 8],
    spacer: [131 - a - s, 124 - b - t, 354, 100],
    'section-after': [31 - a - s, 362 - b - t, 600, 132],
  };
}

function expectedHit(boxes, [x, y]) {
  const inside = ([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height;
  const [left, top] = boxes.inner;
  if (!inside(boxes.inner)) return y >= top + 148 ? 'outer-tail' : 'outer-content';
  if (!inside([left + 2, top + 2, 256, 144])) return 'inner';
  if (inside(boxes.child)) return inside(boxes.grandchild) ? 'grandchild' : 'child';
  for (const id of ['sibling', 'sticky', 'spacer', 'section', 'section-after']) {
    if (inside(boxes[id])) return id;
  }
  const [contentX, afterY] = boxes['section-after'];
  if (inside([contentX, afterY - 280, 600, 36])) return 'before-section';
  if (inside([contentX, afterY + 132, 600, 148])) return 'inner-tail';
  if (inside([contentX, afterY - 280, 600, 428])) return 'inner-content';
  return 'inner';
}

test('네 방향 고정, 부모 경계, 잘림, 역방향 이동과 원점 복귀를 대조한다', () => {
  for (const [i, state] of reference.states.entries()) {
    const frames = expectedFrames(offsets[i]);
    assert.deepEqual(state.frames, frames, '상자 ' + i);
    assert.deepEqual(state.hits, points.map((p) => expectedHit(frames, p)), '입력 ' + i);
  }
  for (const [a, b] of [[14, 22], [9, 23], [5, 24], [0, 25], [11, 26]]) {
    assert.deepEqual(reference.states[a], reference.states[b]);
  }
});

test('백분율의 기준은 가장 가까운 영역에서 테두리와 양쪽 패딩을 뺀 길이다', () => {
  const inputs = [
    [260, 148, 2, [6, 9, 6, 3], ['25%', '50%', '25%', '25%']],
    [260, 148, 2, [0, 0, 0, 0], ['25%', '50%', '25%', '25%']],
    [260, 148, 4, [3, 13, 5, 7], ['25%', '50%', '25%', '25%']],
    [238, 168, 3, [3, 13, 5, 7], ['25%', '25%', '25%', '25%']],
    [260, 148, 2, [6, 9, 6, 3], ['12.5%', '18.75%', '12.5%', '18.75%']],
    [260, 148, 2, [6, 9, 6, 3], ['10%', '15%', '10%', '15%']],
    [260, 148, 2, [6, 9, 6, 3], ['8px', '0%', '25%', '8px']],
    [260, 148, 2, [6, 9, 6, 3], ['105%', '100%', '120%', '150%']],
    [260, 148, 2, [6, 9, 6, 3], ['auto', '25%', 'auto', '25%']],
    [260, 148, 2, [6, 9, 6, 3], ['25%', 'auto', '25%', 'auto']],
    [260, 148, 2, [6, 9, 6, 3], ['0%', 'auto', '0%', 'auto']],
    [260, 148, 2, [6, 9, 6, 3], ['auto', '0%', 'auto', '0%']],
  ];
  assert.equal(reference.variants.length, inputs.length);
  for (const [i, v] of reference.variants.entries()) {
    const {width, height, border, padding, edges} = v;
    assert.deepEqual([width, height, border, padding, edges], inputs[i]);
    assert.deepEqual(v.client, [width - border * 2, height - border * 2]);
    const [t, r, b, l] = padding;
    const x = 26 + border + l;
    const y = 74 + border + t;
    const w = v.client[0] - l - r;
    const h = v.client[1] - t - b;
    const distances = edges.map((value, k) => {
      if (value === 'auto') return null;
      if (value.endsWith('px')) return parseFloat(value);
      const basis = k < 2 ? h : w;
      return Math.floor(parseFloat(value) * basis * 64 / 100) / 64;
    });
    assert.equal(v.used.length, 4);
    for (const [k, used] of v.used.entries()) {
      if (distances[k] === null) assert.equal(used, 'auto');
      else assert.ok(used.endsWith('px') && Math.abs(parseFloat(used) - distances[k]) < 0.001);
    }
    const [top, bottom, left, right] = distances;
    const normal = right === null ? 100 : left === null ? 354 : 227;
    const expected = [[0, 0], [56, 29], [160, 107], [241, 163], [300, 260]].map(([s, u]) => [
      x + clamp(clamp(normal - s, left ?? -Infinity, right === null ? Infinity : w - 100 - right),
        100 - s, 354 - s),
      y + clamp(clamp(142 - u, top ?? -Infinity, bottom === null ? Infinity : h - 28 - bottom),
        42 - u, 238 - u),
    ]);
    assert.deepEqual(v.results, expected, '조건 ' + i);
  }
});
