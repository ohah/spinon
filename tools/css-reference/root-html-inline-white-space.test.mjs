import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { cardStyle, cell, scale as phoneScale, scaledCards, step, whiteSpaceCards } from './inline-white-space-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-inline-white-space';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('번호를 나누면 마지막 상자만 한 줄 높아진다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const heights = state => chrome[state].map(({ box }) => box[3]);
  assert.equal(chrome.initial.length, 11);
  assert.deepEqual(heights('changed').map((height, i) => height - heights('initial')[i]), [0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 24]);
  assert.deepEqual(chrome.changed.map(({ box }) => box.slice(0, 3)), chrome.initial.map(({ box }) => box.slice(0, 3)));
});

test('비교한 카드가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read(references + 'inline-white-space.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  const cards = whiteSpaceCards();
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.deepEqual([cards.length, new Set(cards).size], [778, 778]);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
  const phone = JSON.parse(read(references + 'inline-white-space-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
  // 픽셀은 같은 행의 수와, 같은 색이 이어지는 열의 수로 줄여 적었다.
  for (const [{ cases }, ratio] of [[pixels, 1], [phone, phoneScale]]) {
    for (const { html, pixels: rows } of cases) {
      assert.equal(rows.reduce((sum, [count]) => sum + count, 0), cell[1] * ratio, html);
      assert.ok(rows.every(([, runs]) => runs.reduce((sum, run, i) => sum + (i % 2 ? 0 : run), 0) === cell[0] * ratio), html);
    }
  }
});

const colors = { day: [144, 219, 199], coupon: [255, 233, 168], link: [201, 80, 122] };

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 날짜와 번호가 묶인 채로 넘어가고, 풀면 앞줄부터 찬다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const boxes = chrome[state].map(({ box }) => box);
      /** 줄에서 이 색이 있는 가로 범위. 없으면 `null`이다. */
      const span = (color, y, height) => {
        let [left, right] = [Infinity, -Infinity];
        for (let row = Math.round(y * scale); row < Math.round((y + height) * scale); row++) {
          for (let x = 0; x < Math.round(360 * scale); x++) {
            const pixel = screens.device.getPixel(x, origin + row);
            if (colors[color].every((value, i) => Math.abs(value - pixel[i]) <= 2)) [left, right] = [Math.min(left, x), Math.max(right, x + 1)];
          }
        }
        return left < right ? [left / scale, right / scale] : null;
      };
      const [day, coupon, link] = [boxes[2], boxes[8], boxes[10]];
      const lines = ([, y, , height]) => Array.from({ length: height / 24 }, (_, i) => y + i * 24);
      const near = (actual, expected, label) => assert.ok(Math.abs(actual - expected) <= 1, [platform, state, label, actual, expected].join(' '));
      const dayLines = lines(day).map(y => span('day', y + 2, 20));
      if (state === 'initial') {
        // 날짜는 둘째 줄의 처음에 한 덩어리로 놓인다.
        assert.equal(dayLines[0], null);
        near(dayLines[1][0], 32, '날짜의 왼쪽');
      } else {
        // 첫 줄의 끝까지 차고 나머지가 둘째 줄의 처음으로 이어진다.
        assert.ok(dayLines[0][0] > 150 && dayLines[0][1] > 300, String(dayLines[0]));
        near(dayLines[1][0], 32, '이어진 날짜의 왼쪽');
        assert.ok(dayLines[1][1] < 100, String(dayLines[1]));
      }
      const linkLines = lines(link).map(y => span('link', y + 2, 20));
      assert.equal(linkLines[0], null);
      // 자르기 전에는 상자의 오른쪽 끝까지 글자가 있다.
      assert.ok(linkLines[1][1] > (state === 'initial' ? 324 : 300) && linkLines[1][1] <= 328.5, String(linkLines[1]));
      // 글자의 왼쪽에는 글꼴이 정한 틈이 있다.
      if (state === 'changed') assert.ok(linkLines[2][0] >= 32 && linkLines[2][0] < 35, String(linkLines[2]));
      // 공백 세 칸이 그대로 있어서 바탕이 글자보다 넓다.
      const [left, right] = span('coupon', coupon[1] + 2, 20);
      assert.ok(right - left > 110, [left, right].join(' '));
      const texts = [boxes[0], ...[2, 4, 6, 8, 10].map(i => boxes[i])].map(([x, y, width, height]) => [x, y, x + width, y + height]);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, boxes[9][1] + boxes[9][3]], texts, 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 400, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 400_000, String(compared));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 14, texts: [7, 7], folder: 'c15', changes: 2, platforms: confirmed });
