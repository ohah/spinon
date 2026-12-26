import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { cell, inlineAbsolutePages, inlineAbsoluteStyle, scale } from './inline-absolute-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-inline-absolute';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const step = 8;

test('글에 붙은 상자만 옮겨 가고 줄과 카드는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [10, 10]);
  const [count, dot, tip] = [1, 5, 8];
  // 숫자는 글자의 오른쪽 끝에, 점은 이름의 앞뒤에, 풀이는 밑줄 친 낱말의 왼쪽과 오른쪽 끝에 맞춘다.
  assert.deepEqual([before, after].map(boxes => boxes[count]), [[122.969, 21, 22, 22], [122.969, 29, 22, 22]]);
  assert.deepEqual([before, after].map(boxes => boxes[dot][0] - 36), [35.453, -12]);
  assert.equal(before[tip][0], 36);
  assert.ok(after[tip][0] > 36 && after[tip][1] === before[tip][1]);
  for (const i of [0, 2, 3, 4, 6, 7, 9]) assert.deepEqual(after[i], before[i], String(i));
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const pages = inlineAbsolutePages();
  assert.equal(pages.length, 240);
  for (const own of [1, scale]) {
    const reference = JSON.parse(read(references + 'inline-absolute-pages' + (own === 1 ? '' : '-' + own) + '.json'));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, inlineAbsoluteStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const { pixels, hits, size } of reference.cases) {
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own !== 1) continue;
      assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
      assert.ok(size.every((side, axis) => side >= cell[axis]));
    }
  }
});

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = {
  shared: [
    [20, 23, 107, 49], [38, 82, 68, 102], [89, 82, 119, 102], [140, 82, 186, 102], [36, 122, 66, 142],
    [36, 162, 128, 182], [132, 162, 196, 182], [196, 162, 277, 182], [36, 202, 181, 222], [180, 202, 311, 222], [36, 274, 133, 294],
  ],
  initial: [[114, 22, 121, 37], [46, 235, 176, 251]],
  changed: [[114, 34, 121, 49], [136, 235, 215, 251]],
};
/** 숫자와 갈래의 밑줄, 점, 풀이가 놓이는 자리의 색 */
const colors = {
  initial: [[115, 22.5, '#c9507a'], [115, 49, '#edf2f7'], [50, 105, '#244878'], [104, 105, '#ffffff'], [75, 132, '#2f855a'], [28, 132, '#ffffff'], [60, 255, '#142a46'], [200, 255, '#ffffff']],
  changed: [[115, 22.5, '#edf2f7'], [115, 49, '#c9507a'], [50, 105, '#ffffff'], [104, 105, '#244878'], [75, 132, '#ffffff'], [28, 132, '#c9507a'], [60, 255, '#ffffff'], [200, 255, '#142a46']],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글에 붙은 상자를 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 330], textAreas(proof, platform, state, [...texts.shared, ...texts[state]]), 3);
      // 둥근 모서리의 곡선 위에서 섞인 픽셀만 조금 다르다.
      assert.deepEqual(different.filter(([, , difference]) => difference > 12).slice(0, 5), [], label);
      assert.ok(different.length < 260, label + ' ' + different.length);
      assert.ok(compared > 680_000, label + ' ' + compared);
      for (const [x, y, color] of colors[state]) {
        const at = [...screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own))].slice(0, 3);
        const expected = color.match(/\w\w/g).map(value => parseInt(value, 16));
        assert.ok(at.every((value, i) => Math.abs(value - expected[i]) <= 2), label + ' ' + [x, y, color, at]);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 15, texts: [17, 17], firstRevision: 2, changes: 7, folder: 'c12', platforms: confirmed });
