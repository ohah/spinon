import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { alignCardStyle, alignStyleSheet, aligned, cell, image, scale as phoneScale, scaledCards, step } from './inline-atom-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-vertical-align';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('꼬리표는 줄의 아래로 내려가고, 올린 글이 있는 줄은 16px 높아져 아래의 카드를 민다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [11, 11]);
  before.forEach(([x, y, width, height], i) => {
    const [down, taller] = i === 3 ? [28, 0] : i === 4 || i === 5 ? [0, 16] : i > 5 ? [16, 0] : [0, 0];
    assert.deepEqual(after[i], [x, y + down, width, height + taller], String(i));
  });
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'vertical-align.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual([reference.image, reference.style], [image, alignStyleSheet]);
  assert.deepEqual(reference.cases.map(({ html }) => html), aligned.paragraphs());
  assert.equal(reference.cases.length, 477);
  const cards = aligned.cards();
  const pixels = JSON.parse(read(references + 'vertical-align-pixels.json'));
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, alignCardStyle]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 5);
  const phone = JSON.parse(read(references + 'vertical-align-pixels-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
});

/** 글자가 있는 자리. 단위는 CSS px이다. */
const heading = [[16, 16, 90, 48], [90, 80, 170, 116]];
const texts = {
  initial: [...heading, [180, 73, 210, 91], [50, 158, 215, 200], [126, 238, 252, 270]],
  changed: [...heading, [180, 101, 210, 119], [50, 158, 215, 216], [126, 254, 252, 286]],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글자와 둥근 모서리를 뺀 모든 픽셀이 글을 옮기기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const [state, shift, badge] of [['initial', 0, ['201,80,122', 176, 74]], ['changed', 16, ['47,133,90', 176, 102]]]) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 300 + shift], textAreas(proof, platform, state, texts[state]), 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 200, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 600_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3);
      // 꼬리표, 화분, 줄의 아래와 가운데, 위에 맞춘 막대이다.
      const expected = [badge, ['47,133,90', 56, 96], ['36,72,120', 44, 276 + shift], ['47,133,90', 76, 242 + shift], ['144,219,199', 108, 280 + shift], ['255,255,255', 44, 262 + shift], ['255,255,255', 76, 272 + shift]];
      for (const [rgb, x, y] of expected) assert.equal(color(x, y).join(), rgb, state + ' ' + [x, y]);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: [16, 16], texts: [9, 9], images: 2, folder: 'c15', changes: 2, platforms: confirmed });
