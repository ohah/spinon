import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bidiParagraphs, bidiStyleSheet } from './bidi-text-samples.mjs';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-bidi-text';
const fixture = 'tests/fixtures/css/c17/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('방향을 바꾸면 막대는 줄의 오른쪽 끝으로 가고 점은 글의 왼쪽으로 간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [12, 12]);
  // 안내판의 막대 셋과 점 둘. 문단은 32px에서 328px까지이다.
  const [bars, dots] = [[3, 5, 7], [4, 6]];
  before.forEach(([x, y, width, height], i) => {
    const mirrored = bars.includes(i) || dots.includes(i) ? 360 - x - width : x;
    assert.deepEqual(after[i], [mirrored, y, width, height], String(i));
  });
  for (const i of bars) assert.equal(before[i][0], 38);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'bidi-text.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.equal(reference.style, bidiStyleSheet);
  assert.deepEqual(reference.cases.map(({ html }) => html), bidiParagraphs());
  assert.equal(reference.cases.length, 832);
  assert.equal(reference.cases.flatMap(({ lines }) => lines).length, 1565);
});

const rows = [[72, 104], [104, 136], [136, 168]];
/** 글자와 점이 있는 자리. 막대와 바깥 여백은 뺀다. 단위는 CSS px이다. */
const hidden = {
  initial: [[16, 16, 140, 48], [52, 72, 200, 168], [150, 204, 308, 268]],
  changed: [[16, 16, 140, 48], [160, 72, 308, 168], [150, 204, 308, 268]],
};
const [green, mint, navy, pink, text] = [[47, 133, 90], [144, 219, 199], [36, 72, 120], [201, 80, 122], [20, 42, 70]];

/** 줄에서 색이 같은 픽셀이 처음과 마지막에 나오는 열. 글자는 테두리가 번지므로 가운데의 짙은 색만 센다. */
function columns(screens, scale, origin, [top, bottom], color) {
  const found = [];
  for (let x = Math.round(24 * scale); x < Math.round(336 * scale); ++x) {
    for (let y = Math.round(top * scale); y < Math.round(bottom * scale); ++y) {
      if (screens.device.getPixel(x, origin + y).slice(0, 3).every((value, i) => Math.abs(value - color[i]) <= 2)) {
        found.push(x);
        break;
      }
    }
  }
  assert.ok(found.length, String(color));
  return [found[0], found.at(-1)];
}

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 줄마다 막대와 글자, 점이 글의 방향대로 놓이고 나머지 픽셀은 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 292], textAreas(proof, platform, state, hidden[state]), 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 200, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 400_000, String(compared));
      const lines = [[rows[0], green, pink], [rows[1], mint, pink], [rows[2], navy]];
      for (const [row, ...marks] of lines) {
        const [bar, dot] = marks.map(color => columns(screens, scale, origin, row, color));
        const letters = columns(screens, scale, origin, row, text);
        const order = [bar, letters, ...dot ? [dot] : []];
        if (state === 'changed') order.reverse();
        order.slice(1).forEach(([left], i) => assert.ok(order[i][1] < left, state + ' ' + row + ' ' + JSON.stringify(order)));
      }
      // 아랍어 줄은 언제나 막대에서 시작해 왼쪽으로 간다.
      for (const [row, color] of [[[204, 236], green], [[236, 268], mint]]) {
        const [bar, letters] = [color, text].map(value => columns(screens, scale, origin, row, value));
        assert.ok(letters[1] < bar[0], state + ' ' + row);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 15, texts: [10, 9], folder: 'c17', platforms: confirmed });
