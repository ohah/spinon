import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (name) => readFileSync(new URL('../../tests/fixtures/css/' + name, import.meta.url));
const reference = JSON.parse(file('references/c12-5-sticky-scroller.json'));
const offsets = [
  [0, 0, 0, 0], [0, 27, 0, 0], [0, 28, 0, 0], [0, 29, 0, 0],
  [0, 96, 0, 0], [0, 96, 20, 0], [0, 96, 20, 18], [0, 96, 22, 18],
  [0, 96, 23, 19], [0, 96, 58, 58], [12, 96, 58, 58], [0, 109, 36, 10],
  [0, 110, 36, 10], [0, 111, 36, 10], [0, 144, 36, 10], [0, 160, 36, 10],
  [14, 160, 36, 10], [0, 180, 36, 10], [0, 212, 36, 10], [0, 96, 58, 58],
  [0, 96, 0, 0], [0, 0, 0, 0], [0, 96, 36, 10],
];

test('고정 블록 속 스크롤의 실제 이동량과 두 축 끝을 확인한다', () => {
  assert.equal(reference.htmlSha256, createHash('sha256')
    .update(file('c12/position-sticky-scroller.html')).digest('hex'));
  assert.match(reference.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(reference.viewport, [360, 260, 1]);
  assert.deepEqual(reference.childSize, [140, 46, 198, 104]);
  assert.deepEqual(reference.states.map(({ outer, inner, child }) => [outer, inner, ...child]), offsets);
  assert.deepEqual(reference.points, [
    [52, 75], [52, 76], [52, 89], [52, 90], [52, 91], [52, 92],
    [52, 99], [52, 100], [57, 110], [58, 110], [35, 124], [36, 124],
    [163, 124], [164, 124], [52, 137], [52, 138], [52, 139], [52, 140],
    [151, 153], [151, 154], [52, 169], [52, 170], [27, 114], [28, 114],
  ]);
});

function framesAt([outer, inner, x, y]) {
  const top = 118 - outer - inner;
  const pinned = Math.min(Math.max(top, 90 - outer), top + 82);
  return {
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
      return inScrollport && inside(boxes.grandchild) ? 'grandchild' : 'child';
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

test('자식의 스크롤은 내부 콘텐츠만 옮기고 부모 잘림과 자식 테두리를 보존한다', () => {
  for (const [index, state] of reference.states.entries()) {
    const frames = framesAt(offsets[index]);
    assert.deepEqual(state.frames, frames, '상자 ' + index);
    assert.deepEqual(state.hits, reference.points.map((p) => hit(frames, p)), '입력 ' + index);
  }
});

test('끝점·고정 위치·원점으로 돌아오면 같은 화면과 입력 대상을 복원한다', () => {
  for (const [before, after] of [[9, 19], [4, 20], [0, 21]]) {
    assert.deepEqual(reference.states[before], reference.states[after]);
  }
});
