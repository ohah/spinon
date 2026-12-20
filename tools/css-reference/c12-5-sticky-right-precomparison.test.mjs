import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-right.json'));
const offsets = [
  [0, 0, 0, 0], [0, 0, 75, 0], [0, 0, 76, 0], [0, 0, 77, 0],
  [0, 0, 140, 0], [16, 0, 140, 0], [0, 10, 140, 12], [16, 10, 140, 12],
  [0, 0, 249, 0], [0, 0, 250, 0], [0, 0, 251, 0], [0, 0, 275, 0],
  [0, 0, 356, 0], [0, 0, 76, 0], [0, 0, 0, 0], [0, 0, 140, 0],
];

test('오른쪽 고정 비교 문서와 스크롤 입력을 고정한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-right.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.states.map((state) => state.offsets), offsets);
  assert.deepEqual(reference.points, [
    [167, 118], [166, 124], [210, 123], [238, 137], [239, 137],
    [209, 138], [254, 145], [255, 145], [266, 124], [267, 124],
    [283, 124], [284, 124], [171, 104], [219, 123], [210, 146],
  ]);
});

function expectedFrames([a, b, s, t]) {
  const x = Math.max(243 - s, Math.min(417 - s, 167)) - a;
  const y = 118 - b - t;
  return {
    inner: [26 - a, 74 - b, 260, 148],
    section: [231 - a - s, y, 300, 176],
    sticky: [x, y, 100, 28],
    child: [x, y, 72, 20],
    grandchild: [x + 42, y + 4, 50, 22],
    sibling: [x, y + 20, 88, 8],
    'section-after': [31 - a - s, y + 176, 600, 132],
  };
}

// 안쪽 테두리와 자식의 overflow:clip은 서로 다른 좌표계로 판정한다.
function expectedHit(boxes, [x, y]) {
  const inside = ([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height;
  if (!inside(boxes.inner)) return 'outer-content';
  const [left, top] = boxes.inner;
  if (!inside([left + 2, top + 2, 256, 144])) return 'inner';
  if (inside(boxes.child)) return inside(boxes.grandchild) ? 'grandchild' : 'child';
  if (inside(boxes.sibling)) return 'sibling';
  if (inside(boxes.sticky)) return 'sticky';
  if (inside(boxes.section)) return 'section';
  const [contentX, afterY] = boxes['section-after'];
  if (inside([contentX, afterY - 212, 600, 36])) return 'before-section';
  if (x >= contentX && x < contentX + 600) return 'inner-content';
  return 'inner';
}

test('두 경계와 외부 스크롤에서 일곱 상자 및 열다섯 지점이 모델과 일치한다', () => {
  for (const [index, state] of reference.states.entries()) {
    const frames = expectedFrames(offsets[index]);
    assert.deepEqual(state.frames, frames, '상자 ' + index);
    assert.deepEqual(state.hits, reference.points.map((p) => expectedHit(frames, p)), '입력 ' + index);
  }
});

test('역방향 이동, 원점 복귀와 재진입에서 이전 상태를 복원한다', () => {
  for (const [before, after] of [[2, 13], [0, 14], [4, 15]]) {
    assert.deepEqual(reference.states[before], reference.states[after]);
  }
});
