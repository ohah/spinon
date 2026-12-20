import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const file = (path) => readFileSync(new URL('../../tests/fixtures/css/' + path, import.meta.url));
const oracle = JSON.parse(file('references/c12-5-sticky-fractional-hit.json'));

function hit(x, y, boxes) {
  if (x <= -0.5 || x >= 359.5 || y <= -0.5 || y >= 259.5) return null;
  for (const [name, left, top, right, bottom] of boxes) {
    if (x + 1 > left && x < right && y + 1 > top && y < bottom) return name;
  }
  return 'base';
}

test('소수 좌표의 고정 상자, 자식, 잘린 손자와 형제의 경계에서 입력 대상을 구별한다', () => {
  assert.match(oracle.browser, /HeadlessChrome[/]159[.]/);
  assert.deepEqual(oracle.viewport, [360, 260, 1]);
  assert.equal(oracle.htmlSha256,
    createHash('sha256').update(file('c12/position-sticky-percent.html')).digest('hex'));
  assert.deepEqual(oracle.samples.map((s) => s.ratio), [0, 10, 12.5, 10.2, 25]);
  for (const {ratio, x, y, points} of oracle.samples) {
    assert.equal(x, 31 + Math.floor(244 * ratio / 100 * 64) / 64);
    assert.equal(y, 82 + Math.floor(132 * ratio / 100 * 64) / 64);
    const boxes = [
      // 상대 위치로 그린 손자는 정적 형제보다 위에 있다.
      ['grandchild', x + 42, y + 4, x + 72, y + 20],
      ['sibling', x, y + 20, x + 88, y + 28],
      ['child', x, y, x + 72, y + 20],
      ['sticky', x, y, x + 100, y + 28],
      ['section', -122, -45, 258, 199],
    ];
    assert.equal(points.length, 32);
    for (const [a, b, expected] of points) {
      assert.equal(hit(a, b, boxes), expected, `${ratio}% (${a}, ${b})`);
    }
  }
});

test('일반 상자의 소수 위치, 잘림과 화면 바깥 좌표를 구별한다', () => {
  const boxes = [
    ['front', 23.75, 30.25, 35.5, 40.25],
    ['clip', 20.5, 30.25, 35.5, 40.25],
  ];
  assert.equal(oracle.plain.length, 31);
  for (const [x, y, expected] of oracle.plain) {
    assert.equal(hit(x, y, boxes), expected, `(${x}, ${y})`);
  }
});
