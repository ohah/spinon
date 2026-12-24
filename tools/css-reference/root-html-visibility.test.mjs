import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, step, styleSheet, visibilityCards } from './visibility-samples.mjs';

const name = 'root-html-visibility';
const fixture = 'tests/fixtures/css/c08/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('숨긴 상자를 보이게 해도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 8);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'visibility.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual([reference.cell, reference.step, reference.style], [cell, step, styleSheet]);
  assert.deepEqual(reference.cases.map(({ html }) => html), visibilityCards);
  for (const { hits } of reference.cases) assert.equal(hits.length, cell[0] / step * (cell[1] / step));
});

/** 글자가 있는 줄. 단위는 CSS px이다. */
const texts = [[30, 28, 330, 84], [34, 127, 330, 183], [30, 226, 330, 254]];
/** 둥근 모서리가 있는 상자. `[왼쪽, 위, 오른쪽, 아래, 반지름]` */
const curves = [[16, 16, 344, 96, 16], [16, 112, 344, 197.4, 16]];

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 숨긴 상자의 자리가 비어 있고 나머지는 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 265], texts, 3);
      const onCurve = ([x, y]) => curves.some(([left, top, right, bottom, radius]) =>
        Math.min(x + 1 - left * scale, right * scale - x) <= radius * scale + 1 && Math.min(y + 1 - top * scale, bottom * scale - y) <= radius * scale + 1);
      assert.deepEqual(different.filter(pixel => !onCurve(pixel)).slice(0, 5), [], platform + ' ' + state);
      assert.ok(different.length < 600 && compared > 300_000, [different.length, compared].join(' '));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3).join();
      // 숨긴 상자의 테두리와 배경, 첫 줄이 있을 자리
      const places = [[17, 150], [30, 120], [300, 190]].map(at => color(...at));
      assert.deepEqual(places, state === 'initial' ? Array(3).fill('237,242,247') : ['36,72,120', '255,233,168', '255,233,168']);
      const ink = new Set(Array.from({ length: Math.round(140 * scale) }, (_, x) => screens.device.getPixel(Math.round(34 * scale) + x, origin + Math.round(141 * scale))[0]));
      assert.equal(ink.size === 1, state === 'initial');
      // 빈칸에 숨긴 낱말과 상자
      const blank = new Set(Array.from({ length: Math.round(40 * scale) }, (_, x) => screens.device.getPixel(Math.round(148 * scale) + x, origin + Math.round(240 * scale)).join()));
      assert.equal(blank.size, 1);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 11, texts: [5, 6], images: 0, folder: 'c08', platforms: confirmed });
