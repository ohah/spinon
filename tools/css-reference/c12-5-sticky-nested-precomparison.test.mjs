import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-nested.json'));
const offsets = [
  [0, 0], [0, 7], [0, 8], [0, 9], [0, 27], [0, 28], [0, 29], [0, 96], [12, 96],
  [0, 109], [0, 110], [0, 111], [0, 143], [0, 144], [0, 145], [0, 160], [14, 160],
  [0, 180], [0, 212], [0, 144], [0, 28], [0, 0], [0, 96],
];

test('중첩 고정의 브라우저 입력과 실제 이동량을 확인한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-nested.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.states.map(({ outer, inner }) => [outer, inner]), offsets);
  assert.deepEqual(reference.points, [
    [52, 75], [52, 76], [52, 89], [52, 90], [52, 109], [52, 110],
    [130, 115], [130, 116], [163, 130], [164, 130], [130, 135], [130, 136],
    [52, 120], [52, 169], [52, 170], [27, 114], [28, 114], [190, 115],
  ]);
});

function framesAt([outer, inner]) {
  const y = 118 - outer - inner;
  const parent = Math.min(Math.max(y, 90 - outer), y + 82);
  const child = Math.min(Math.max(parent, 110 - outer), parent + 54);
  return {
    inner: [26, 74 - outer, 260, 148],
    section: [34, y, 224, 176],
    sticky: [34, parent, 130, 80],
    child: [34, child, 156, 26],
    grandchild: [130, child + 6, 56, 30],
    sibling: [34, parent + 26, 120, 14],
    'section-after': [34, y + 176, 224, 132],
  };
}

function hit(boxes, [x, y]) {
  const inside = ([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height;
  if (!inside([28, boxes.inner[1] + 2, 256, 144])) return 'inner';
  if (inside(boxes.sticky)) {
    if (inside(boxes.child)) return inside(boxes.grandchild) ? 'grandchild' : 'child';
    if (inside(boxes.sibling)) return 'sibling';
    return 'sticky';
  }
  if (inside(boxes.section)) return 'section';
  if (inside(boxes['section-after'])) return 'section-after';
  if (inside([34, boxes.section[1] - 36, 224, 36])) return 'before-section';
  if (inside([34, boxes.section[1] + 308, 224, 148])) return 'inner-tail';
  return 'inner';
}

test('부모와 자식의 고정 구간, 두 잘림의 교집합과 형제의 입력 순서를 확인한다', () => {
  for (const [index, state] of reference.states.entries()) {
    const frames = framesAt(offsets[index]);
    assert.deepEqual(state.frames, frames, '상자 ' + index);
    assert.deepEqual(state.hits, reference.points.map((p) => hit(frames, p)), '입력 ' + index);
  }
});

test('역방향 이동과 원점 복귀 후 같은 장면으로 돌아온다', () => {
  for (const [before, after] of [[13, 19], [5, 20], [0, 21], [7, 22]]) {
    assert.deepEqual(reference.states[before], reference.states[after]);
  }
});
