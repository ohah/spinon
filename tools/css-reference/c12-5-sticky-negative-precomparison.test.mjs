import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-negative.json'));
const offsets = [
  [0, 0, 0, 0],
  [0, 0, 64, 25],
  [0, 0, 65, 26],
  [0, 0, 66, 27],
  [0, 0, 120, 78],
  [0, 0, 189, 142],
  [0, 0, 226, 153],
  [0, 0, 227, 154],
  [0, 0, 228, 155],
  [0, 0, 229, 156],
  [0, 0, 230, 157],
  [0, 0, 287, 180],
  [0, 0, 288, 191],
  [0, 0, 289, 192],
  [0, 0, 312, 192],
  [0, 0, 312, 250],
  [0, 0, 312, 251],
  [0, 0, 356, 422],
  [0, 0, 312, 0],
  [0, 0, 0, 192],
  [16, 10, 312, 192],
  [16, 10, 0, 0],
  [0, 0, 312, 251],
  [0, 0, 288, 191],
  [0, 0, 65, 26],
  [0, 0, 0, 0],
  [0, 0, 312, 192],
];
const points = [
  [27, 76],
  [28, 75],
  [28, 76],
  [35, 80],
  [41, 89],
  [42, 89],
  [54, 80],
  [28, 90],
  [57, 97],
  [58, 97],
  [69, 90],
  [70, 90],
  [28, 98],
  [192, 198],
  [193, 198],
  [234, 202],
  [235, 202],
  [264, 217],
  [265, 217],
  [193, 218],
  [283, 219],
  [284, 219],
  [283, 220],
  [177, 110],
  [138, 95],
  [60, 219],
  [50, 85],
  [32, 82],
  [29, 76],
  [31, 82],
  [73, 96],
  [86, 120],
];

test('Chrome 입력과 소스, 실제 스크롤 이동량을 고정한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-negative.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.innerSize, [256, 144, 612, 566]);
  assert.deepEqual(reference.states.map((state) => state.offsets), offsets);
  assert.deepEqual(reference.points, points);
  assert.equal(new Set(points.map(String)).size, 32);
});

const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
function expectedFrames([a, b, s, t]) {
  // 거리가 음수여도 부모 콘텐츠의 경계와 스크롤 영역의 잘림은 그대로 적용한다.
  const x = clamp(clamp(258 - s, -30, 193), 131 - s, 385 - s) - a;
  const y = clamp(clamp(224 - t, 70, 198), 124 - t, 320 - t) - b;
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
  for (const [a, b] of [[16, 22], [12, 23], [2, 24], [0, 25], [14, 26]]) {
    assert.deepEqual(reference.states[a], reference.states[b]);
  }
});

test('음수 길이와 백분율, auto, 양 끝이 충돌할 때의 위치를 확인한다', () => {
  const edges = [
    ['-12px', '-12px', '-25%', '-18px'],
    ['-10%', 'auto', '-10%', 'auto'],
    ['auto', '-10%', 'auto', '-10%'],
    ['-10.2%', '25%', '-10.2%', '25%'],
    ['25%', '-10.2%', '25%', '-10.2%'],
    ['-0.1px', '0px', '-0.1px', '0px'],
    ['0px', '-0.1px', '0px', '-0.1px'],
    ['-125%', 'auto', '-125%', 'auto'],
    ['auto', '-125%', 'auto', '-125%'],
    ['-8px', '150%', '-8px', '150%'],
    ['105%', '-4px', '110%', '-2px'],
    ['-0.01%', 'auto', '-0.01%', 'auto'],
    ['-1px', 'auto', 'auto', 'auto'],
    ['auto', '-1px', 'auto', 'auto'],
    ['auto', 'auto', '-1px', 'auto'],
    ['auto', 'auto', 'auto', '-1px'],
  ];
  const scroll = [[0, 0], [56, 29], [160, 107], [241, 163], [300, 260], [340, 200]];
  assert.deepEqual(reference.variants.map((v) => v.edges), edges);
  for (const [i, v] of reference.variants.entries()) {
    const distance = edges[i].map((value, k) => {
      if (value === 'auto') return null;
      const n = parseFloat(value);
      const pixels = value.endsWith('px') ? n : n * (k < 2 ? 132 : 244) / 100;
      return Math.trunc(pixels * 64) / 64;
    });
    assert.equal(v.used.length, 4);
    for (const [k, actual] of v.used.entries()) {
      if (distance[k] === null || edges[i][k].endsWith('px')) assert.equal(actual, edges[i][k]);
      else assert.ok(actual.endsWith('px') && Math.abs(parseFloat(actual) - distance[k]) < 0.001);
    }
    const [top, bottom, left, right] = distance;
    // 100px 너비의 상자를 양쪽 자동 여백으로 맞추면 원래 왼쪽은 258이다.
    const normal = right === null ? 131 : left === null ? 385 : 258;
    const expected = scroll.map(([x, y]) => [
      clamp(clamp(normal - x, left === null ? -Infinity : 31 + left,
        right === null ? Infinity : 175 - right), 131 - x, 385 - x),
      clamp(clamp(224 - y, top === null ? -Infinity : 82 + top,
        bottom === null ? Infinity : 186 - bottom), 124 - y, 320 - y),
    ]);
    assert.deepEqual(v.results, expected, '조건 ' + i);
  }
});
