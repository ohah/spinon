import assert from 'node:assert/strict';
import { test } from 'node:test';
import { absoluteCards, anchorCases, cell, elementCards, fixedCases, pointCases, rootCases, scale, scaledCount, step, styleSheet, turnedCases } from './absolute-samples.mjs';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { source } from './rounded-clip-samples.mjs';

const name = 'root-html-absolute';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('메뉴를 펼쳐도 Chrome에서 다른 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [initial, changed] = ['initial', 'changed'].map(state => chrome[state].map(({ box }) => box));
  assert.equal(initial.length, 10);
  // 펼친 메뉴는 단추 바로 아래에서 다음 글을 덮는다.
  const [menu] = changed.splice(7, 1);
  assert.deepEqual(menu, [28, 236, 154, 68]);
  assert.deepEqual(changed, initial);
  const article = initial[7];
  assert.ok(menu[1] < article[1] && menu[1] + menu[3] > article[1]);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const load = file => JSON.parse(read(references + file + '.json'));
  const cards = [...absoluteCards(), ...elementCards(source)];
  const pixels = load('absolute'), scaled = load('absolute-' + scale), boxes = load('absolute-boxes');
  for (const { agent } of [pixels, scaled, boxes]) assert.match(agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, styleSheet]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.deepEqual([scaled.scale, scaled.cases.map(({ html }) => html)], [scale, cards.slice(0, scaledCount)]);
  assert.deepEqual(boxes.anchors.map(({ html }) => html), [...anchorCases, ...turnedCases]);
  assert.deepEqual(boxes.fixed.map(({ html }) => html), fixedCases);
  assert.deepEqual(boxes.points.map(({ html, points }) => ({ html, points })), pointCases);
  assert.deepEqual(boxes.roots.map(({ styles }) => styles), rootCases);
  // 바로 옆에서 대상이 달라지는 점은 비교하지 않는다. 그런 점은 열에 하나보다 적다.
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
});

/** 글자가 있는 자리. 배지의 너비는 글꼴을 따르므로 배지 전체를 넣는다. 단위는 CSS px이다. */
const texts = [[16, 8, 110, 40], [262, 54, 336, 86], [28, 154, 130, 178], [30, 202, 60, 226], [72, 196, 76, 232], [28, 254, 250, 278]];
const menuTexts = [[42, 242, 110, 266], [42, 274, 110, 298]];

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글자를 뺀 모든 픽셀이 메뉴를 펼치기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const isOpen = state === 'changed';
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 350], textAreas(proof, platform, state, isOpen ? [...texts, ...menuTexts] : texts), 3);
      // iOS에서는 배지의 둥근 모서리도 비교한다. 곡선 위에서 섞인 픽셀만 조금 다르다.
      const limit = platform === 'ios' ? 8 : 0;
      assert.deepEqual(different.filter(([, , difference]) => difference > limit).slice(0, 5), [], platform + ' ' + state);
      assert.ok(different.length < 200 && compared > 700_000, [different.length, compared].join(' '));
      const at = (x, y) => screens.device.getPixel(x, y).slice(0, 3).join();
      const color = (x, y) => at(Math.round(x * scale), origin + Math.round(y * scale));
      // 화면 위의 막대, 사진 위로 나온 배지, 사진 아래의 설명, 메뉴의 테두리가 놓이는 자리다.
      assert.deepEqual([[350, 20], [300, 58], [200, 166], [100, 237]].map(spot => color(...spot)),
        ['36,72,120', '201,80,122', '213,221,229', isOpen ? '36,72,120' : '237,242,247'], state);
      // 아래의 단추는 이 화면의 오른쪽 아래에서 16px 안쪽에 있다.
      const [width, height] = JSON.parse(read(proof + state + '/' + platform + '.json')).draw.match(/surface_texture=(\d+)x(\d+)/).slice(1).map(Number);
      const [right, bottom] = [width - 16 * scale, origin + height - 16 * scale].map(Math.round);
      assert.deepEqual([at(right - 2, bottom - 2), at(right + 2, bottom - 2), at(right - 2, bottom + 2)], ['201,80,122', '237,242,247', '237,242,247'], state);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: [13, 16], texts: [7, 9], images: 0, folder: 'c12', platforms: confirmed });
