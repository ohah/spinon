import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-multi.json'));
const offsets = [
  [0, 0, 0, 0],
  [0, 0, 90, 49],
  [0, 0, 91, 50],
  [0, 0, 92, 51],
  [0, 0, 160, 92],
  [0, 0, 218, 133],
  [0, 0, 219, 134],
  [0, 0, 220, 135],
  [0, 0, 241, 163],
  [0, 0, 345, 229],
  [0, 0, 346, 230],
  [0, 0, 347, 231],
  [0, 0, 356, 251],
  [0, 0, 356, 422],
  [0, 0, 241, 0],
  [0, 0, 0, 163],
  [0, 0, 0, 90],
  [0, 0, 160, 0],
  [16, 0, 241, 163],
  [0, 10, 241, 163],
  [16, 10, 241, 163],
  [16, 10, 0, 0],
  [0, 0, 347, 231],
  [0, 0, 219, 134],
  [0, 0, 91, 50],
  [0, 0, 0, 0],
  [0, 0, 241, 163],
];
const points = [
  [39, 89],
  [38, 90],
  [39, 90],
  [80, 94],
  [81, 94],
  [110, 109],
  [111, 109],
  [39, 110],
  [126, 117],
  [127, 117],
  [138, 105],
  [139, 105],
  [85, 118],
  [166, 174],
  [167, 174],
  [209, 178],
  [238, 193],
  [239, 193],
  [254, 201],
  [255, 201],
  [266, 193],
  [267, 193],
  [283, 130],
  [284, 130],
  [52, 76],
  [60, 219],
  [60, 220],
  [85, 100],
  [119, 102],
  [130, 114],
  [72, 154],
  [180, 150],
];

test('비대칭 패딩과 두 축의 실제 스크롤 이동량을 고정한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-multi.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.innerSize, [256, 144, 612, 566]);
  assert.deepEqual(reference.states.map((state) => state.offsets), offsets);
  assert.deepEqual(reference.points, points);
});

const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
function expectedFrames([a, b, s, t]) {
  // 중앙 정렬된 정상 위치가 고정 범위를 벗어나면 부모 콘텐츠의 경계까지 이동한다.
  const x = Math.min(385 - s, clamp(258 - s, 39, 167)) - a;
  const y = Math.min(320 - t, clamp(224 - t, 90, 174)) - b;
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
  for (const [a, b] of [[11, 22], [6, 23], [2, 24], [0, 25], [8, 26]]) {
    assert.deepEqual(reference.states[a], reference.states[b]);
  }
});

test('여백이 0인 고정 블록에서 비어 있지 않은 모든 방향 조합을 대조한다', () => {
  assert.equal(reference.combinations.length, 15);
  for (const [index, { insets, results }] of reference.combinations.entries()) {
    const mask = index + 1;
    assert.deepEqual(insets, [8, 12, 8, 8].map((px, bit) => mask & (1 << bit) ? px : null));
    const x = mask & 4 ? 39 : -110;
    const y = mask & 2 ? 174 : 224;
    const endY = mask & 1 ? 90 : 61;
    assert.deepEqual(results, [[131, y], [131, endY], [x, y], [x, endY]]);
  }
});

test('양쪽 거리가 충돌하면 시작 방향과 부모 경계가 우선하며 auto와 0은 다르다', () => {
  assert.deepEqual(reference.collisions, [
    { insets: [70, 60, 84, 110], results: [[131, 152], [115, 152], [115, 152], [115, 152], [29, 20]] },
    { insets: [50, 54, 60, 84], results: [[131, 132], [91, 132], [91, 132], [91, 132], [29, 20]] },
    { insets: [0, 0, 0, 0], results: [[175, 186], [175, 186], [98, 114], [31, 82], [29, 20]] },
    { insets: [null, 140, null, 180], results: [[131, 124], [75, 95], [-5, 46], [-5, 46], [-5, -76]] },
    { insets: [145, null, 270, null], results: [[301, 227], [301, 227], [225, 210], [144, 157], [29, 20]] },
  ]);
});
