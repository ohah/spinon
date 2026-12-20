import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-bottom.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-bottom.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.deepEqual(oracle.states.map(({ outer, inner }) => [outer, inner]), [
  [0, 0], [0, 39], [0, 40], [0, 41], [0, 96], [24, 96], [0, 139],
  [0, 140], [0, 141], [0, 212], [0, 300], [0, 40], [0, 0], [0, 96],
]);
assert.deepEqual(oracle.states[0], oracle.states[12]);
assert.deepEqual(oracle.states[2], oracle.states[11]);
assert.deepEqual(oracle.states[4], oracle.states[13]);
assert.equal(oracle.points.length, 9);
assert.equal(new Set(oracle.points.map(String)).size, 9);
for (const { frames, hits, outer, inner } of oracle.states) {
  assert.equal(hits.length, oracle.points.length);
  assert.equal(Object.keys(frames).length, 8);
  const y = Math.max(218 - inner, Math.min(318 - inner, 178)) - outer;
  assert.deepEqual(frames.sticky, [34, y, 180, 28]);
  assert.deepEqual(frames.spacer, [34, 218 - inner - outer, 224, 100]);
  assert.deepEqual(frames.grandchild, [46, y + 4, 56, 22]);
  assert.deepEqual(frames['section-after'], [34, 382 - inner - outer, 224, 132]);
}
assert.deepEqual(oracle.states.at(-1).hits.slice(0, 2), ['grandchild', 'sticky']);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
const colors = new Set(['db3344', '249b75', '3355dd', 'ffb833']
  .map((hex) => String([...Buffer.from(hex, 'hex'), 255])));
function compare(name, image, left, top, width, height) {
  function center(x, y) {
    return image.getPixel(
      left + Math.floor((x + 0.5) * width / chrome.width),
      top + Math.floor((y + 0.5) * height / chrome.height),
    );
  }
  for (const [x, y] of oracle.points) {
    assert.deepEqual(center(x, y), chrome.getPixel(x, y), `${name} 지점 (${x}, ${y})`);
  }
  const seen = new Set();
  let count = 0;
  for (let y = 0; y < chrome.height; y++) {
    for (let x = 0; x < chrome.width; x++) {
      const expected = chrome.getPixel(x, y);
      const actual = center(x, y);
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      seen.add(String(actual));
      count++;
    }
  }
  assert.deepEqual(seen, colors);
  assert.equal(count, 180 * 28);
  console.log(`${name}에서 9개 지점과 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
for (const [name, digest] of Object.entries(read('builds.json').images)) {
  assert.equal(hash(name), digest);
}
