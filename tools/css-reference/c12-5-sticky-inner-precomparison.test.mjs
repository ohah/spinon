import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-inner.json'));
const offsets = [
  [0, 0, 0, 0], [0, 27, 0, 0], [0, 28, 0, 0], [0, 29, 0, 0],
  [0, 96, 0, 0], [0, 96, 0, 7], [0, 96, 0, 8], [0, 96, 0, 9],
  [0, 96, 36, 30], [0, 96, 58, 73], [0, 96, 58, 74], [0, 96, 58, 75],
  [0, 96, 58, 86], [0, 96, 58, 102], [12, 96, 36, 30], [0, 109, 36, 30],
  [0, 110, 36, 30], [0, 111, 36, 30], [0, 144, 36, 30], [0, 160, 36, 30],
  [14, 160, 36, 30], [0, 180, 36, 30], [0, 212, 36, 30], [0, 96, 58, 74],
  [0, 96, 0, 8], [0, 0, 0, 0], [0, 96, 36, 30],
];

test('고정 블록의 안쪽 고정 장면에서 실제 이동량과 두 축 끝을 확인한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-inner.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.childSize, [140, 46, 198, 148]);
  assert.deepEqual(reference.states.map(({ outer, inner, child }) => [outer, inner, ...child]), offsets);
  assert.deepEqual(reference.points, [
    [52, 75], [52, 76], [52, 89], [52, 90],
    [52, 91], [52, 92], [52, 101], [52, 102],
    [57, 110], [58, 110], [35, 115], [36, 115],
    [119, 114], [120, 114], [52, 109], [52, 110],
    [52, 121], [52, 122], [149, 114], [150, 114],
    [163, 124], [164, 124], [52, 137], [52, 138],
    [52, 140], [151, 154], [52, 169], [52, 170],
  ]);
});

function framesAt([outer, inner, x, y]) {
  const top = 118 - outer - inner;
  const pinned = Math.min(Math.max(top, 90 - outer), top + 82);
  const pin = Math.min(Math.max(pinned + 20 - y, pinned + 12), pinned + 86 - y);
  return {
    pin: [58 - x, pin, 128, 20],
    mark: [72 - x, pin + 8, 84, 16],
    tail: [40 - x, pinned + 92 - y, 100, 54],
    inner: [26, 74 - outer, 260, 148],
    section: [34, top, 224, 176],
    sticky: [34, pinned, 130, 80],
    child: [34, pinned, 144, 50],
    grandchild: [58 - x, pinned + 20 - y, 176, 86],
    sibling: [34, pinned + 50, 120, 14],
    'section-after': [34, top + 176, 224, 132],
  };
}

function hit(boxes, [x, y]) {
  const inside = ([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height;
  if (!inside([28, boxes.inner[1] + 2, 256, 144])) return 'inner';
  if (inside(boxes.sticky)) {
    if (inside(boxes.child)) {
      const inScrollport = inside([36, boxes.child[1] + 2, 140, 46]);
      if (!inScrollport) return 'child';
      if (inside(boxes.pin)) return inside(boxes.mark) ? 'mark' : 'pin';
      if (inside(boxes.grandchild)) return 'grandchild';
      return inside(boxes.tail) ? 'tail' : 'child';
    }
    if (inside(boxes.sibling)) return 'sibling';
    return 'sticky';
  }
  if (inside(boxes.section)) return 'section';
  if (inside(boxes['section-after'])) return 'section-after';
  if (inside([34, boxes.section[1] - 36, 224, 36])) return 'before-section';
  if (inside([34, boxes.section[1] + 308, 224, 148])) return 'inner-tail';
  return 'inner';
}

test('안쪽 고정 요소의 기준선과 손자의 잘림은 움직이는 스크롤 영역을 따른다', () => {
  for (const [index, state] of reference.states.entries()) {
    const frames = framesAt(offsets[index]);
    assert.deepEqual(state.frames, frames, '상자 ' + index);
    assert.deepEqual(state.hits, reference.points.map((p) => hit(frames, p)), '입력 ' + index);
  }
});

test('끝점·고정 위치·원점으로 돌아오면 같은 화면과 입력 대상을 복원한다', () => {
  for (const [before, after] of [[10, 23], [6, 24], [0, 25], [8, 26]]) {
    assert.deepEqual(reference.states[before], reference.states[after]);
  }
});
