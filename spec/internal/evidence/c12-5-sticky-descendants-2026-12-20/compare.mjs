import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (name) => readFileSync(new URL(name, import.meta.url));
const read = (name) => JSON.parse(file(name));
const sha = (path) => createHash('sha256').update(file(path)).digest('hex');
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json');
assert.equal(sha('../../../../' + oracle.html), oracle.sha256);
const state = oracle.states.at(-1);
assert.deepEqual([state.outer, state.inner], [0, 160]);
const chrome = decodeRgbaPng(file('chrome.png'));
const device = decodeRgbaPng(file('android.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
assert.deepEqual([device.width, device.height], [945, 683]);

const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);

for (const [i, [x, y]] of oracle.points.entries()) {
  assert.deepEqual(chrome.getPixel(x, y), state.rgba[i]);
}

// Chrome 또는 앱에 네 색 중 하나가 보이는 지점을 모두 검사해 누락과 번짐을 함께 찾는다.
const colors = new Set(state.rgba.slice(0, 4).map(String));
assert.equal(colors.size, 4);
function compare(name, image, left, top, width, height) {
  function center(x, y) {
    return image.getPixel(
      left + Math.floor((x + 0.5) * width / chrome.width),
      top + Math.floor((y + 0.5) * height / chrome.height),
    );
  }
  for (const [i, [x, y]] of oracle.points.entries()) {
    assert.deepEqual(center(x, y), state.rgba[i], `${name} 지점 (${x}, ${y})`);
  }
  let checked = 0;
  for (let y = 0; y < chrome.height; y++) {
    for (let x = 0; x < chrome.width; x++) {
      const expected = chrome.getPixel(x, y);
      const actual = center(x, y);
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      checked++;
    }
  }
  assert.equal(checked, 180 * 28);
  console.log(`Chrome과 ${name}의 고정 지점 9개와 네 색의 CSS 픽셀 중심 ${checked}개가 일치합니다.`);
}

compare('Android PixelCopy', device, 0, 0, 945, 683);
// 이 시뮬레이터의 전체 화면 캡처에서 본문을 감싸는 영역이다. Metal 표면 표본은 ios.log에 있다.
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
