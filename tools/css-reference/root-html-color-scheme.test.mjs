import assert from 'node:assert/strict';
import { test } from 'node:test';
import { metas, page, places, preferences, roots } from './color-scheme-samples.mjs';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-color-scheme';
const fixture = 'tests/fixtures/css/c19/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('화면을 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 8);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 조건이 목록과 같고 바탕과 글자가 같은 화면을 따른다', () => {
  const reference = JSON.parse(read(references + 'color-schemes.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual(reference.places, places);
  const inputs = preferences.flatMap(preference => metas.flatMap(meta => roots.map(root => ({ preference, meta, root }))));
  assert.deepEqual(reference.rows.map(({ preference, meta, root }) => ({ preference, meta, root })), inputs);
  for (const { preference, meta, root, html, colors: [plain, pair, both, night, canvas] } of reference.rows) {
    assert.equal(html, page(meta, root));
    const isDark = canvas[0] === 18;
    assert.deepEqual(canvas, isDark ? [18, 18, 18] : [255, 255, 255]);
    assert.deepEqual(plain, isDark ? [255, 255, 255] : [0, 0, 0]);
    const [light, dark] = [[10, 20, 30], [240, 230, 220]];
    assert.deepEqual([pair, both, night], [isDark ? dark : light, preference === 'dark' ? dark : light, dark]);
  }
});

for (const platform of Object.keys(platforms)) {
  test(platform + ' · 바탕과 상자의 픽셀이 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    const border = Math.floor(3 * scale) / scale;
    const top = 76 + border;
    const texts = [[32, 24, 328, 52], [16 + border, top, 344 - border, top + 36]];
    const bottom = top + 36 + border + 16 + 32 + 12;
    const screens = ['initial', 'changed'].map(state => loadScreens(proof, platform, state));
    for (const screen of screens) {
      const { compared, different } = differentPixels(screen, platform, [0, 0, 360, bottom], texts, 2);
      assert.deepEqual(different.slice(0, 5), [], platform);
      assert.ok(compared > 300_000);
    }
    // 글자의 자리에서 가장 밝거나 어두운 픽셀은 글자의 색이다.
    const extremes = screens.map(({ device }) => {
      const [left, right, from, to] = [32 * scale, 120 * scale, top * scale + 6, (top + 36) * scale - 6].map(Math.round);
      const values = [];
      for (let y = from; y < to; ++y) for (let x = left; x < right; ++x) values.push(device.getPixel(x, origin + y)[0]);
      return [Math.min(...values), Math.max(...values)];
    });
    assert.deepEqual(extremes, [[18, 255], [0, 255]]);
  });
}

checkMobileRuns({ name, chrome, boxes: 11, texts: 3, folder: 'c19' });
