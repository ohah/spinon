import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bases, colors, pages, textColor } from './color-samples.mjs';
import { useNames } from './colors-browser.mjs';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-colors';
const fixture = 'tests/fixtures/css/c19/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('카드의 색을 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 7);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 색이 목록과 같다', () => {
  const painted = JSON.parse(read(references + 'painted-colors.json'));
  assert.match(painted.agent, /Chrome\/159\./);
  assert.deepEqual([painted.colors, painted.bases, painted.pages, painted.textColor], [colors, bases, pages, textColor]);
  assert.deepEqual(Object.keys(painted.painted), useNames);
  for (const rows of Object.values(painted.painted)) {
    assert.deepEqual(rows.map(row => row.length), bases.map(() => colors.length));
  }
  assert.equal(painted.canvases.length, pages.length);
  // 배경과 글자, 테두리에 칠한 색은 모두 같다. 밑줄은 글자가 투명해서 `currentColor`가 투명하다.
  const { background, text, border, underline } = painted.painted;
  assert.deepEqual([text, border], [background, background]);
  underline.forEach((row, base) => row.forEach((color, i) => {
    if (!colors[i].toLowerCase().includes('currentcolor')) assert.deepEqual(color, background[base][i], colors[i]);
  }));
});

for (const platform of Object.keys(platforms)) {
  test(platform + ' · 칠한 픽셀이 같은 배율의 Chrome과 같다', () => {
    const { scale } = platforms[platform];
    // 테두리의 너비는 기기의 픽셀로 내려가므로 마지막 상자의 높이가 배율마다 다르다.
    const border = Math.floor(6 * scale) / scale;
    const bottom = 148 + 36 + 2 * border;
    const texts = [[40, 36, 320, 64], [16 + border, 148 + border, 344 - border, bottom - border]];
    const screens = ['initial', 'changed'].map(state => loadScreens(proof, platform, state));
    for (const screen of screens) {
      const { compared, different } = differentPixels(screen, platform, [0, 0, 360, bottom], texts, 2);
      assert.deepEqual(different.slice(0, 5), [], platform);
      assert.ok(compared > 350_000);
    }
    // 카드 밖의 픽셀은 두 상태에서 같고, 카드에는 뒤의 색이 더 비친다.
    const { origin } = platforms[platform];
    const color = ({ device }, x, y) => [...device.getPixel(Math.round(x * scale), origin + Math.round(y * scale))].slice(0, 3);
    const [before, after] = screens;
    for (const [x, y] of [[20, 20], [30, 110], [64, 110], [345, 300]]) assert.deepEqual(color(before, x, y), color(after, x, y));
    assert.ok(color(before, 36, 34).every((channel, i) => channel > color(after, 36, 34)[i]));
  });
}

checkMobileRuns({ name, chrome, boxes: 10, texts: 3, folder: 'c19' });
