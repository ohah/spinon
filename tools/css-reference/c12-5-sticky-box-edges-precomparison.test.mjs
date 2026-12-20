import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-box-edges.json'));
const offsets = [
  [0, 0, 0, 0],
  [0, 0, 100, 69],
  [0, 0, 101, 70],
  [0, 0, 102, 71],
  [0, 0, 160, 100],
  [0, 0, 208, 133],
  [0, 0, 209, 134],
  [0, 0, 210, 135],
  [0, 0, 241, 163],
  [0, 0, 325, 209],
  [0, 0, 326, 210],
  [0, 0, 327, 211],
  [0, 0, 356, 422],
  [0, 0, 241, 0],
  [0, 0, 0, 163],
  [16, 0, 241, 163],
  [0, 10, 241, 163],
  [16, 10, 241, 163],
  [16, 10, 0, 0],
  [0, 0, 356, 220],
  [0, 0, 340, 280],
  [0, 0, 356, 246],
  [0, 0, 327, 211],
  [0, 0, 209, 134],
  [0, 0, 101, 70],
  [0, 0, 0, 0],
  [0, 0, 241, 163],
];
const points = [
  [38, 90],
  [39, 89],
  [39, 90],
  [40, 91],
  [41, 92],
  [48, 96],
  [49, 96],
  [90, 100],
  [91, 100],
  [120, 115],
  [121, 115],
  [49, 116],
  [136, 123],
  [137, 123],
  [154, 104],
  [155, 104],
  [158, 137],
  [159, 137],
  [48, 133],
  [48, 134],
  [48, 137],
  [48, 138],
  [147, 154],
  [148, 155],
  [266, 201],
  [267, 201],
  [28, 76],
  [31, 81],
  [39, 100],
  [107, 106],
  [156, 111],
  [130, 112],
];

test('Chrome 입력과 소스, 실제 스크롤 이동량을 고정한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-box-edges.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.innerSize, [256, 144, 612, 566]);
  assert.deepEqual(reference.states.map((state) => state.offsets), offsets);
  assert.deepEqual(reference.points, points);
  assert.equal(new Set(points.map(String)).size, 32);
});

const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
function expectedFrames([a, b, s, t]) {
  // 양쪽 제약과 부모 콘텐츠 경계에는 고정 블록의 테두리 바깥 치수를 사용한다.
  const x = clamp(clamp(248 - s, 39, 147), 131 - s, 365 - s) - a;
  const y = clamp(clamp(224 - t, 90, 154), 124 - t, 300 - t) - b;
  return {
    inner: [26 - a, 74 - b, 260, 148],
    section: [119 - a - s, 118 - b - t, 380, 244],
    sticky: [x, y, 120, 48],
    child: [x + 10, y + 6, 72, 20],
    grandchild: [x + 52, y + 10, 50, 22],
    sibling: [x + 10, y + 26, 88, 8],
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
  for (const [a, b] of [[11, 22], [6, 23], [2, 24], [0, 25], [8, 26]]) {
    assert.deepEqual(reference.states[a], reference.states[b]);
  }
});

test('상자 크기 기준, 면별 테두리와 패딩에 따라 자식의 시작점이 바뀐다', () => {
  const inputs = [
    ['border-box', 120, 48, '4px 6px 10px 8px', [2, 4, 4, 2]],
    ['content-box', 100, 28, '4px 6px 10px 8px', [2, 4, 4, 2]],
    ['content-box', 120, 48, '4px 6px 10px 8px', [2, 4, 4, 2]],
    ['border-box', 140, 68, '4px 6px 10px 8px', [2, 4, 4, 2]],
    ['border-box', 120, 48, '4px 6px 10px 8px', [0, 0, 0, 0]],
    ['border-box', 120, 48, '0px', [2, 4, 4, 2]],
    ['border-box', 120, 48, '2% 1% 2% 1%', [2, 4, 4, 2]],
    ['content-box', 100, 28, '2% 1% 2% 1%', [2, 4, 4, 2]],
    ['border-box', 120, 48, '0px 0px 0px 9px', [0, 0, 3, 0]],
    ['border-box', 120, 48, '2px 4px 6px 8px', [5, 0, 0, 3]],
  ];
  const scroll = [[0, 0], [160, 107], [241, 163], [327, 211], [356, 300]];
  assert.equal(reference.variants.length, inputs.length);
  for (const [i, v] of reference.variants.entries()) {
    const [sizing, width, height, padding, border] = inputs[i];
    assert.deepEqual([v.sizing, v.width, v.height, v.padding, v.border], inputs[i]);
    // 백분율 패딩은 부모 콘텐츠 너비를 네 방향에 공통으로 사용한다.
    const parts = padding.split(' ');
    const used = border.map((_, k) => {
      const token = parts[k % parts.length];
      return token.endsWith('%') ? Math.trunc(354 * parseFloat(token) * 64 / 100) / 64 : parseFloat(token);
    });
    assert.equal(v.used.length, 4);
    for (const [k, n] of used.entries()) assert.ok(Math.abs(n - v.used[k]) < 0.00001);
    const [top, right, bottom, left] = border.map((n, k) => n + used[k]);
    const w = width + (sizing === 'content-box' ? left + right : 0);
    const h = height + (sizing === 'content-box' ? top + bottom : 0);
    const expected = scroll.map(([s, t]) => {
      const x = clamp(clamp(131 + (354 - w) / 2 - s, 39, 267 - w), 131 - s, 485 - w - s);
      const y = clamp(clamp(224 - t, 90, 202 - h), 124 - t, 348 - h - t);
      return [[x, y, w, h], [x + left, y + top, 72, 20]];
    });
    assert.deepEqual(v.results, expected, '조건 ' + i);
  }
  for (const [a, b] of [[0, 1], [2, 3]]) {
    assert.deepEqual(reference.variants[a].results, reference.variants[b].results);
  }
});
