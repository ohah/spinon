import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cardStyle, cell, outlineCards, scale, useCards } from './outline-samples.mjs';

const name = 'root-html-outline';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('다른 요금제를 둘러도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 9);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 카드가 생성기의 결과와 같다', () => {
  const [shapes, orders, lines] = outlineCards();
  const files = { 'outline-shapes': shapes, 'outline-orders': orders, 'outline-lines': lines, 'outline-uses': useCards };
  const small = { 'outline-shapes': 120, 'outline-lines': 80, 'outline-uses': useCards.length };
  assert.deepEqual(Object.values(files).map(cards => cards.length), [260, 200, 200, 37]);
  const check = (file, cards, own) => {
    const reference = JSON.parse(read(references + file + '.json'));
    assert.match(reference.agent, /Chrome\/159\./);
    assert.deepEqual([reference.cell, reference.style, reference.scale], [cell, cardStyle, own]);
    assert.deepEqual(reference.cases.map(({ html }) => html), cards);
    for (const { pixels } of reference.cases) assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * (own ?? 1));
  };
  for (const [file, cards] of Object.entries(files)) check(file, cards);
  for (const [file, count] of Object.entries(small)) check(file + '-' + scale, files[file].slice(0, count), scale);
});

/** 글자가 놓인 곳. 단위는 CSS px이다. */
const texts = [[16, 16, 90, 46], [32, 68, 80, 100], [270, 68, 330, 100], [32, 132, 80, 164], [270, 132, 330, 164],
  [16, 188, 127.9, 216], [130.6, 192.3, 281.6, 212], [15.4, 220.1, 131.6, 239.7], [134.2, 217, 206, 243]];
/** 고른 요금제와 다른 요금제의 선에서 바깥 끝. 둥근 모서리의 곡선은 섞인 픽셀이 조금 다를 수 있다. */
const rings = [[10, 54, 350, 114], [10, 118, 350, 178]];

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 고른 요금제와 두 줄에 걸친 글, 안쪽 점선을 Chrome과 같은 자리에 두른다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 330], textAreas(proof, platform, state, texts), 3);
      const onCurve = ([x, y]) => rings.some(([left, top, right, bottom]) => {
        const [across, down] = [Math.min(x - left * own, right * own - x), Math.min(y - top * own, bottom * own - y)];
        return across >= -1 && down >= -1 && across <= 19 * own && down <= 19 * own;
      });
      // 점선에서는 선분 끝의 섞인 픽셀만 조금 다르다. 선분의 자리가 한 픽셀 어긋나면 색이 통째로 달라진다.
      const isWithin = (at, sides) => sides.some(([from, to]) => at >= from * own - 1 && at <= to * own + 1);
      const isDashEnd = ([x, y, off]) => off < 20 && (isWithin(y, [[266, 268], [308, 310]]) || isWithin(x, [[22, 24], [336, 338]]));
      assert.deepEqual(different.filter(pixel => !onCurve(pixel) && !isDashEnd(pixel)).slice(0, 5), [], platform + ' ' + state);
      const curves = different.filter(onCurve).map(pixel => pixel[2]);
      assert.ok(curves.length < 400 && Math.max(0, ...curves) < 100, [platform, state, curves.length, Math.max(0, ...curves)].join(' '));
      assert.ok(compared > 600_000, String(compared));
      // 고른 요금제만 굵은 선으로 두른다. 카드의 왼쪽 끝에서 바깥으로 5px 떨어진 자리를 본다.
      const isChosen = [84, 148].map(y => screens.device.getPixel(Math.round(11.5 * own), origin + Math.round(y * own))[0] < 60);
      assert.deepEqual(isChosen, [state === 'initial', state === 'changed']);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 12, texts: 7, changes: 2, folder: 'c22', platforms: confirmed });
