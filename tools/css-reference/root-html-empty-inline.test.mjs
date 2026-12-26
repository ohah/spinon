import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { cardStyle, cell, emptyCards, emptyParagraphs, emptyStyleSheet, scale as phoneScale, scaledCards, step } from './empty-inline-samples.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-empty-inline';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('선을 늘이면 마지막 도시가 다음 줄로 넘어가 첫 카드가 28px 높아지고 아래의 카드를 민다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [7, 7]);
  before.forEach(([x, y, width, height], i) => {
    const [down, taller] = i === 1 || i === 2 ? [0, 28] : i > 2 ? [28, 0] : [0, 0];
    assert.deepEqual(after[i], [x, y + down, width, height + taller], String(i));
  });
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'empty-inlines.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.equal(reference.style, emptyStyleSheet);
  assert.deepEqual(reference.cases.map(({ html }) => html), emptyParagraphs());
  assert.equal(reference.cases.length, 1239);
  const cards = emptyCards();
  const pixels = JSON.parse(read(references + 'empty-inline-pixels.json'));
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.equal(cards.length, 203);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 5);
  const phone = JSON.parse(read(references + 'empty-inline-pixels-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
});

/** 글자가 있는 자리. 단위는 CSS px이다. */
const heading = [16, 16, 122, 48];
const texts = {
  initial: [heading, [31, 72, 70, 100], [107, 72, 147, 100], [184, 72, 224, 100], [49, 204, 89, 232], [108, 204, 149, 232], [168, 204, 208, 232]],
  changed: [heading, [31, 72, 70, 128], [239, 72, 279, 100], [49, 232, 89, 260], [108, 232, 149, 260], [168, 232, 208, 260]],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글자와 둥근 모서리를 뺀 모든 픽셀이 선을 늘이기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const [state, down] of [['initial', 0], ['changed', 28]]) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 250 + down], textAreas(proof, platform, state, texts[state]), 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 200, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 500_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3).join();
      const [green, mint, pink, navy, white] = ['47,133,90', '144,219,199', '201,80,122', '36,72,120', '255,255,255'];
      // 구간의 선과 막대의 세 부분, 색인의 세 표시이다.
      const own = state === 'initial' ? [[navy, 88, 84], [white, 88, 90], [navy, 165, 84], [green, 88, 150], [mint, 96, 150], [pink, 208, 150], [white, 216, 150]]
        : [[navy, 80, 84], [navy, 230, 84], [navy, 300, 84], [green, 178, 178], [mint, 186, 178], [mint, 238, 178], [pink, 298, 178], [white, 306, 178]];
      for (const [rgb, x, y] of [...own, [green, 38, 218 + down], [mint, 97, 218 + down], [pink, 157, 218 + down]]) assert.equal(color(x, y), rgb, state + ' ' + [x, y]);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: [10, 10], texts: [5, 5], images: 0, folder: 'c15', changes: 2, platforms: confirmed });
