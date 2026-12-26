import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { cell as ruleCell, rulePages, ruleStyle, scale } from './reset-rule-samples.mjs';
import { cell as resetCell, resetPages, resetStyle } from './reset-samples.mjs';

const name = 'root-html-resets';
const fixture = 'tests/fixtures/css/c04/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('초기화 CSS를 고치지 않고 층에 넣고, 바꾸어도 상자가 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.equal(before.length, 14);
  assert.deepEqual(after, before);
  const preflight = read('tests/fixtures/css/resets/tailwind-4-preflight.css').toString().trimEnd();
  assert.ok(read(fixture + '.html').toString().includes('@layer base {\n/* Tailwind CSS 4.3.5 preflight.css, MIT License. Copyright (c) Tailwind Labs, Inc. */\n' + preflight + '\n}'));
});

for (const [file, make, cell, style, count] of [['reset-pages', resetPages, resetCell, resetStyle, 54], ['reset-rule-pages', rulePages, ruleCell, ruleStyle, 120]]) {
  test(file + ' · 비교한 문서가 생성기의 결과와 같다', () => {
    const pages = make();
    assert.equal(pages.length, count);
    for (const own of [1, scale]) {
      const reference = JSON.parse(read(references + file + (own === 1 ? '' : '-' + own) + '.json'));
      assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, style]);
      assert.deepEqual(reference.cases.map(({ css, html }) => [css, html]), pages.map(({ css, html }) => [css, html]));
      for (const { pixels, hits, cursors } of reference.cases) {
        assert.equal(pixels.reduce((sum, [lines]) => sum + lines, 0), cell[1] * own);
        if (own !== 1 || file === 'reset-pages') continue;
        assert.equal(hits.length, cell[0] * cell[1] / reference.step ** 2);
        assert.equal(cursors.length, hits.length);
      }
    }
  });
}

test('무작위 문서에 층과 중첩 규칙, 조건, 입력을 바꾸는 속성이 고루 있다', () => {
  const pages = rulePages();
  for (const [pattern, least] of [[/@layer/, 60], [/&/, 60], [/@media/, 60], [/@supports/, 50], [/pointer-events:none/, 50], [/isolation:isolate/, 30], [/!important/, 50]]) {
    const found = pages.filter(({ css }) => pattern.test(css)).length;
    assert.ok(found >= least, pattern.source + ' ' + found);
  }
});

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = [
  [18, 20, 140, 52], [30, 76, 130, 100], [30, 132, 130, 157], [30, 188, 130, 213], ...[70, 126, 182].map(y => [272, y + 6, 312, y + 31]),
  [34, 256, 240, 280], [30, 324, 150, 348], [30, 396, 130, 420], [100, 440, 260, 476],
];
/** 켜고 끈 버튼과 도움말의 색 */
const colors = {
  shared: [[262, 88, '#244878'], [180, 116.4, '#e2e8f0'], [18, 268, '#dd6b20'], [220, 340, '#c6f6d5'], [300, 340, '#68d391'], [300, 408, '#bee3f8'], [8, 500, '#edf2f7']],
  initial: [[262, 145, '#e2e8f0'], [262, 200, '#f3f6f9'], [300, 268, '#feebc8']],
  changed: [[262, 145, '#244878'], [262, 200, '#e2e8f0'], [300, 268, '#fefcbf']],
};
const rgb = color => color.match(/\w\w/g).map(value => parseInt(value, 16));

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 초기화 CSS와 층, 중첩 규칙을 쓴 화면을 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 480], texts, 3);
      // 둥근 모서리의 곡선 위에서 섞인 픽셀만 조금 다르다.
      assert.deepEqual(different.filter(at => at[2] > 12).slice(0, 5), [], label);
      assert.ok(different.length < 400, label + ' ' + different.length);
      assert.ok(compared > 900_000, label + ' ' + compared);
      for (const [x, y, color] of [...colors.shared, ...colors[state]]) {
        const at = [...screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own))].slice(0, 3);
        assert.ok(at.every((value, i) => Math.abs(value - rgb(color)[i]) <= 2), label + ' ' + [x, y, color, at]);
      }
    }
  });
}

for (const platform of confirmed) {
  test(platform + ' · 움직임을 줄이면 그 조건의 규칙이 정한 줄만 바뀐다', () => {
    const { scale: own, origin } = platforms[platform];
    const [before, reduced] = ['', '-reduced-motion'].map(suffix => decodeRgbaPng(read(proof + 'initial/' + platform + suffix + '.png')));
    const [left, top, right, bottom] = [16, 388, 344, 428].map(side => Math.round(side * own));
    let changed = 0;
    // 위의 시계와 아래의 막대는 앱이 그리지 않는다.
    for (let y = origin; y < before.height - 110; y++) {
      for (let x = 0; x < before.width; x++) {
        const [from, to] = [before, reduced].map(image => [...image.getPixel(x, y)].join());
        if (from === to) continue;
        const isInside = x >= left && x < right && y >= origin + top && y < origin + bottom;
        assert.ok(isInside, [x, y, from, to].join(' '));
        changed++;
      }
    }
    assert.ok(changed > 85_000, String(changed));
    assert.deepEqual([...reduced.getPixel(Math.round(300 * own), origin + Math.round(408 * own))].slice(0, 3), rgb('#fbb6ce'));
  });
}

test('Android의 포인터 모양이 C 헤더의 번호마다 하나씩 있다', () => {
  const header = read('crates/spinon-ffi/include/spinon_ffi.h').toString();
  const java = read('platforms/android/app/src/main/java/dev/spinon/bootstrap/PointerCursor.java').toString();
  const names = [...header.matchAll(/^ {2}SPINON_CURSOR_(\w+) = (\d+),$/gm)];
  assert.deepEqual(names.map(([, , number]) => Number(number)), names.map((_, i) => i));
  const types = [...java.match(/int\[\] TYPES = \{([^}]*)\}/)[1].matchAll(/PointerIcon\.TYPE_(\w+),/g)].map(([, type]) => type);
  assert.equal(types.length, names.length);
  for (const [name, type] of [['POINTER', 'HAND'], ['HELP', 'HELP'], ['NOT_ALLOWED', 'NO_DROP'], ['TEXT', 'TEXT'], ['NONE', 'NULL'], ['ZOOM_OUT', 'ZOOM_OUT']]) {
    assert.equal(types[names.findIndex(([, own]) => own === name)], type);
  }
});

checkMobileRuns({ name, chrome, boxes: 18, texts: [11, 11], changes: 3, folder: 'c04', platforms: confirmed });
