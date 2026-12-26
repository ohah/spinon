import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, scale, scrolledPages, scrolledStyle, transformPages, transformStyle } from './transform-samples.mjs';

const name = 'root-html-transform';
const fixture = 'tests/fixtures/css/c23/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const step = 8;

test('변환한 상자만 옮겨 가고 앞뒤의 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [21, 21]);
  const [count, view, cold, bean, knob, done, stage, dialog, sheet] = [2, 4, 7, 9, 13, 15, 16, 17, 20];
  const near = (actual, expected, label) => assert.ok(actual.every((value, i) => Math.abs(value - expected[i]) < 0.02), label + ' ' + actual);
  // 창은 틀의 한가운데에 놓이고, 뒤로 물리면 85%로 줄어든다.
  const middle = ([x, y, width, height]) => [x + width / 2, y + height / 2];
  near(middle(before[dialog]), middle(before[stage]), '창');
  near([after[dialog][2] / before[dialog][2]], [0.85], '창의 너비');
  // 판은 틀의 아래 끝에서 제 높이만큼 올라온다.
  const bottom = ([, y, , height]) => y + height;
  near([before[sheet][1], bottom(after[sheet])], [bottom(before[stage]), bottom(before[stage])], '판');
  near([before[knob][0] - after[knob][0]], [20], '손잡이');
  near([(after[done][0] - before[done][0]) / before[done][2]], [0.425], '막대');
  near([before[view][2] / after[view][2], after[count][2]], [1.35, 30], '그림과 숫자');
  near([before[bean][2] / after[bean][2], after[cold][2] / before[cold][2]], [0.96, 0.96], '항목');
  for (const i of [0, 1, 3, 11, 12, 14, stage]) assert.deepEqual(after[i], before[i], String(i));
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const groups = [['transform-pages', transformPages(), transformStyle, 296], ['transform-scrolled', scrolledPages(), scrolledStyle, 79]];
  for (const [file, pages, style, count] of groups) {
    assert.equal(pages.length, count);
    for (const own of [1, scale]) {
      const reference = JSON.parse(read(references + file + (own === 1 ? '' : '-' + own) + '.json'));
      assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, style]);
      assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
      for (const { pixels, hits } of reference.cases) {
        assert.equal(pixels.reduce((sum, [rows]) => sum + rows, 0), cell[1] * own);
        if (own === 1) assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
      }
      if (file !== 'transform-scrolled') continue;
      for (const [i, { scroll, boxes }] of reference.cases.entries()) {
        const [asked, reached] = [pages[i], { scroll, boxes }].map(at => [...at.scroll, ...at.boxes.flat()]);
        assert.equal(reached.length, asked.length, String(i));
        // 끝을 넘겨 요청한 자리는 문서의 끝에서 멈춘다.
        assert.ok(asked.every((px, axis) => px === 1_000 ? reached[axis] > 0 && reached[axis] < px : Math.abs(px - reached[axis]) < 0.5), String(i));
      }
    }
  }
});

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = {
  shared: [[20, 20, 110, 48], [100, 520, 270, 556]],
  initial: [[106, 14, 124, 36], [28, 180, 200, 208], [30, 234, 230, 264], [64, 398, 240, 450]],
  changed: [[110, 4, 134, 36], [30, 178, 220, 206], [28, 236, 230, 262], [70, 380, 240, 430], [28, 468, 220, 504]],
};
/** 해와 항목, 손잡이, 막대, 창과 판이 놓이는 자리의 색 */
const colors = {
  initial: [[68, 92, '#f6ad55'], [94, 85, '#f6ad55'], [338, 248, '#edf2f7'], [300, 230, '#dbe7f5'], [340, 194, '#ffffff'], [50, 301, '#ffffff'], [28, 301, '#2f855a'], [220, 301, '#cbd5e0'], [290, 424, '#ffffff'], [290, 490, '#5d6b7c']],
  changed: [[68, 92, '#bee3f8'], [94, 85, '#f6ad55'], [338, 248, '#ffffff'], [300, 230, '#ffffff'], [340, 194, '#edf2f7'], [50, 301, '#a0aec0'], [28, 301, '#ffffff'], [220, 301, '#244878'], [290, 424, '#5d6b7c'], [290, 490, '#f6e2a8']],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 옮기고 키운 상자를 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 560], textAreas(proof, platform, state, [...texts.shared, ...texts[state]]), 3);
      // 둥근 모서리의 곡선 위에서 섞인 픽셀만 조금 다르다.
      assert.deepEqual(different.filter(([, , difference]) => difference > 18).slice(0, 5), [], label);
      assert.ok(different.length < 1_000, label + ' ' + different.length);
      assert.ok(compared > 1_140_000, label + ' ' + compared);
      for (const [x, y, color] of colors[state]) {
        const at = [...screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own))].slice(0, 3);
        const expected = color.match(/\w\w/g).map(value => parseInt(value, 16));
        assert.ok(at.every((value, i) => Math.abs(value - expected[i]) <= 2), label + ' ' + [x, y, color, at]);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 24, texts: [8, 8], firstRevision: 2, changes: 8, folder: 'c23', platforms: confirmed });
