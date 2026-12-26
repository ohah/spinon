import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { atomCards, atomParagraphs, cardStyle, cell, image, scale as phoneScale, scaledCards, step, styleSheet, underlineCards } from './inline-atom-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-inline-block';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('꼬리표를 보이게 하면 Chrome에서 다음 줄로 넘어가고 아래의 상자가 36px 내려간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual([chrome.initial.length, chrome.changed.length], [14, 15]);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([after[7][0], after[7][1]], [32, 140]);
  after.splice(7, 1);
  before.slice(7).forEach((box, i) => assert.deepEqual(after[7 + i], [box[0], box[1] + 36, box[2], box[3]]));
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'inline-atoms.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual([reference.image, reference.style], [image, styleSheet]);
  assert.deepEqual(reference.cases.map(({ html }) => html), atomParagraphs());
  assert.equal(reference.cases.length, 779);
  const cards = atomCards();
  const pixels = JSON.parse(read(references + 'inline-atom-pixels.json'));
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 5);
  const phone = JSON.parse(read(references + 'inline-atom-pixels-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
  assert.deepEqual(phone.underlines.map(({ html }) => html), underlineCards);
});

/** 글자가 있는 자리. 단위는 CSS px이다. 꼬리표를 보이게 하면 두 번째 카드가 36px 내려간다. */
const second = [[32, 168, 166, 192], [47, 266, 80, 290], [116, 266, 164, 290]];
const texts = {
  initial: [[16, 16, 60, 48], [68, 18, 88, 46], [51, 72, 246, 96], [43, 104, 90, 132], [117, 104, 154, 132], [181, 104, 213, 132], ...second],
  changed: [[16, 16, 60, 48], [72, 18, 96, 46], [51, 72, 246, 96], [43, 104, 90, 132], [117, 104, 154, 132], [181, 104, 213, 132], [43, 140, 142, 168], ...second.map(([x0, y0, x1, y1]) => [x0, y0 + 36, x1, y1 + 36])],
};

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글자와 둥근 모서리를 뺀 모든 픽셀이 꼬리표를 보이게 하기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const [state, shift, count] of [['initial', 0, '201,80,122'], ['changed', 36, '47,133,90']]) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 310 + shift], textAreas(proof, platform, state, texts[state]), 3);
      // 둥근 상자가 여섯 개보다 많아서 곡선 위의 섞인 픽셀도 많다. 그림과 네모난 상자는 모두 같다.
      assert.ok(different.length < 700, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 600_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3);
      // 제목 옆의 개수, 글 앞의 그림, 꼬리표, 색 견본과 그 테두리, 단추이다.
      const expected = [[count, 66, 32], ['47,133,90', 40, 81.5], ['47,133,90', 38, 118], ['144,219,199', 50, 220 + shift], ['36,72,120', 32.8, 220 + shift], ['36,72,120', 40, 276 + shift]];
      for (const [rgb, x, y] of expected) assert.equal(color(x, y).join(), rgb, state + ' ' + [x, y]);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: [20, 21], texts: [14, 16], images: 1, folder: 'c15', changes: 2, platforms: confirmed });
