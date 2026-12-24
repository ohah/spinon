import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { source } from './rounded-clip-samples.mjs';
import { cell, elementCards, stackingCards, step, styleSheet } from './stacking-samples.mjs';

const name = 'root-html-position';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('카드를 옮겨도 Chrome에서 다른 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 10);
  for (const [index, { box }] of chrome.initial.entries()) {
    // 가운데 카드와 그 안의 글만 왼쪽으로 20px 옮긴다.
    const moved = index === 4 || index === 5 ? 20 : 0;
    assert.deepEqual(chrome.changed[index].box, [box[0] - moved, ...box.slice(1)]);
  }
});

test('겹친 상자의 순서를 비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'stacking.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual([reference.cell, reference.step, reference.style], [cell, step, styleSheet]);
  assert.deepEqual(reference.cases.map(({ html }) => html), [...stackingCards(), ...elementCards(source)]);
  const points = cell[0] / step * cell[1] / step;
  assert.ok(reference.cases.every(({ hits }) => hits.length === points));
});

/** 글자가 있는 자리. 단위는 CSS px이다. */
const texts = park => [[16, 16, 130, 48], [40, 96, 120, 120], [park, 144, park + 80, 168], [136, 192, 216, 216], [222, 240, 304, 264]];

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 글자를 뺀 모든 픽셀이 카드를 올리기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const [state, park, top] of [['initial', 88, '255,233,168'], ['changed', 68, '144,219,199']]) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 275], texts(park), 3);
      assert.deepEqual(different.slice(0, 5), [], platform + ' ' + state);
      assert.ok(compared > 500_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3).join();
      // 두 카드가 겹친 자리, 음수 층, 음수 층을 덮은 카드, 옮긴 배지가 덮은 자리다.
      const spots = [[200, 180], [60, 230], [200, 230], [310, 245]];
      assert.deepEqual(spots.map(at => color(...at)), [top, '201,80,122', '255,233,168', '36,72,120'], state);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 13, texts: 6, images: 0, folder: 'c12', platforms: confirmed });
