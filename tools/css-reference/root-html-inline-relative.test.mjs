import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { cell, inlineRelativePages, inlineRelativeStyle, scale } from './inline-relative-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-inline-relative';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const step = 8;

test('손잡이만 왼쪽으로 옮겨 가고 줄과 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [9, 9]);
  // 막대의 너비 288px에서 60%와 20%만큼 옮긴 자리다.
  assert.deepEqual([before, after].map(boxes => Math.round(boxes[6][0] - 36)), [173, 58]);
  for (const i of [0, 1, 2, 3, 4, 5, 7, 8]) assert.deepEqual(after[i], before[i], String(i));
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const pages = inlineRelativePages();
  assert.equal(pages.length, 150);
  for (const own of [1, scale]) {
    const reference = JSON.parse(read(references + 'inline-relative-pages' + (own === 1 ? '' : '-' + own) + '.json'));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, inlineRelativeStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const { pixels, hits, size } of reference.cases) {
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own !== 1) continue;
      assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
      assert.ok(size.every((side, axis) => side >= cell[axis]));
    }
  }
  // 옮긴 요소와 반투명한 요소, 층의 순서를 정한 요소가 고루 있다.
  for (const [pattern, least] of [[/position:relative/, 120], [/<span[^>]*opacity:/, 50], [/z-index:-1/, 15], [/position:fixed/, 70]]) {
    assert.ok(pages.filter(({ html }) => pattern.test(html)).length >= least, pattern.source);
  }
});

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = {
  shared: [
    [20, 20, 128, 52], [36, 76, 316, 124], [50, 138, 104, 160], [122, 138, 150, 160], [168, 138, 220, 160],
    [36, 172, 82, 200], [92, 168, 146, 194], [152, 172, 172, 200], [36, 230, 112, 256], [132, 230, 166, 256],
  ],
  initial: [[138, 22, 164, 42]],
  changed: [[142, 30, 168, 50]],
};
/** 옮기거나 겹친 요소가 있는 자리의 색 */
const colors = {
  initial: [[134, 32, '#c9507a'], [134, 46, '#edf2f7'], [112, 148, '#bee3f8'], [218, 213, '#244878'], [103, 213, '#d5dde5'], [123, 240, '#ecc1cf']],
  changed: [[138, 26, '#edf2f7'], [138, 40, '#c9507a'], [113, 148, '#f6e2a8'], [218, 213, '#d5dde5'], [103, 213, '#244878'], [123, 240, '#c9507a']],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 옮기고 흐리게 한 글과 상자를 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 270], textAreas(proof, platform, state, [...texts.shared, ...texts[state]]), 3);
      // 둥근 모서리의 곡선 위에서 섞인 픽셀만 조금 다르다.
      assert.deepEqual(different.filter(([, , difference]) => difference > 10).slice(0, 5), [], label);
      assert.ok(different.length < 300, label + ' ' + different.length);
      assert.ok(compared > 480_000, label + ' ' + compared);
      for (const [x, y, color] of colors[state]) {
        const at = [...screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own))].slice(0, 3);
        const expected = color.match(/\w\w/g).map(value => parseInt(value, 16));
        assert.ok(at.every((value, i) => Math.abs(value - expected[i]) <= 2), label + ' ' + [x, y, color, at]);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 12, texts: [19, 18], firstRevision: 2, changes: 5, folder: 'c12', platforms: confirmed });
