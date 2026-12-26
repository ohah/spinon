import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buttonPages, buttonStyle, cell, scale } from './button-samples.mjs';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-buttons';
const fixture = 'tests/fixtures/css/c28/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const step = 8;

test('버튼을 잠그고 꾸며도 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.equal(before.length, 18);
  assert.deepEqual(after, before);
  // 제목과 카드 둘, 줄 다섯을 뺀 나머지가 버튼 열 개다.
  assert.equal(before.filter(([, , width, height]) => width === 72 && height === 36).length, 9);
  assert.deepEqual(before.at(-1), [16, 380, 328, 48]);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const pages = buttonPages();
  assert.equal(pages.length, 150);
  for (const own of [1, scale]) {
    const reference = JSON.parse(read(references + 'button-pages' + (own === 1 ? '' : '-' + own) + '.json'));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, buttonStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const { pixels, hits, size } of reference.cases) {
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own !== 1) continue;
      assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
      assert.ok(size.every((side, axis) => side >= cell[axis]));
    }
  }
  // 꾸미지 않은 버튼과 꾸민 버튼, 못 쓰는 버튼, 어두운 화면의 버튼이 고루 있다.
  for (const [pattern, least] of [[/<button(?! style)/, 130], [/<button[^>]*(background|border)/, 100], [/ disabled/, 110], [/color-scheme:dark/, 45], [/border-radius/, 40]]) {
    assert.ok(pages.filter(({ html }) => pattern.test(html)).length >= least, pattern.source);
  }
});

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = [
  [18, 20, 140, 52], [30, 82, 120, 110], [30, 130, 80, 158], [30, 178, 80, 206], [30, 226, 80, 254], [30, 314, 96, 342],
  ...[[176, 78], [256, 78], [176, 126], [256, 126], [176, 174], [256, 174], [256, 222], [176, 310], [256, 310]].map(([x, y]) => [x + 12, y + 8, x + 60, y + 28]),
  [130, 390, 230, 418],
];
/** 버튼의 면과 선의 색. 못 쓰는 버튼의 선은 배율에 따라 면과 겹치는 너비가 달라서 색도 다르다. */
const colors = {
  shared: [[260, 82, '#efefef'], [290, 78.2, '#767676'], [260, 130, '#244878'], [180, 178, '#efefef'], [260, 226, '#eeeeee'], [290, 222.2, '#d6d6d6'], [260, 314, '#363636']],
  initial: [[180, 82, '#efefef'], [210, 78.2, '#767676'], [180, 314, '#6b6b6b'], [40, 390, '#efefef']],
  changed: [[180, 82, '#eeeeee'], [210, 78.2, '#d6d6d6'], [180, 314, '#363636'], [40, 390, '#c6f6d5']],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 기본 버튼과 꾸민 버튼을 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 440], textAreas(proof, platform, state, texts), 3);
      // 둥근 모서리의 곡선 위에서 섞인 픽셀만 조금 다르다. 어두운 카드의 왼쪽 위 곡선은 Chrome이 네 점만 찍어 칠해서
      // 오른쪽과도 다르다.
      const [left, top, right, bottom] = [16, 292, 30, 306].map(side => side * own);
      const isUneven = ([x, y]) => x >= left && x < right && y >= top - 1 && y < bottom;
      assert.deepEqual(different.filter(at => at[2] > (isUneven(at) ? 80 : 30)).slice(0, 5), [], label);
      assert.ok(different.length < 400, label + ' ' + different.length);
      assert.ok(compared > 900_000, label + ' ' + compared);
      for (const [x, y, common] of [...colors.shared, ...colors[state]]) {
        const color = platform === 'ios' && common === '#d6d6d6' ? '#cfcfcf' : common;
        const at = [...screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own))].slice(0, 3);
        const expected = color.match(/\w\w/g).map(value => parseInt(value, 16));
        assert.ok(at.every((value, i) => Math.abs(value - expected[i]) <= 2), label + ' ' + [x, y, color, at]);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 26, texts: [17, 17], firstRevision: 2, changes: 3, folder: 'c28', platforms: confirmed });
