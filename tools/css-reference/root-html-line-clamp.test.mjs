import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { allCards, cardStyle, cell, clampedCards, scale as phoneScale, scaledCards, step } from './line-clamp-samples.mjs';

const name = 'root-html-line-clamp';
const fixture = 'tests/fixtures/css/c16/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('첫 소식을 펼치면 두 줄만큼 길어지고, 안내 상자는 글의 여백을 밖으로 내보낸다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [12, 12]);
  before.forEach(([x, y, width, height], i) => {
    const [first, note, inside] = [i === 1 || i === 3, i === 10, i === 11];
    const lower = i <= 3 ? 0 : inside ? 38 : 48;
    assert.deepEqual(after[i], [x, y + lower, width, height + (first ? 48 : note ? -20 : 0)], String(i));
  });
  // 두 줄과 세 줄로 정한 글과, 한 줄뿐인 글
  assert.deepEqual([3, 6, 9].map(i => before[i][3]), [48, 72, 24]);
});

test('비교한 카드가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read(references + 'line-clamp.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  const cards = allCards();
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.deepEqual([cards.length, clampedCards().length], [489, 399]);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
  const phone = JSON.parse(read(references + 'line-clamp-2.625.json'));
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

/** 소식의 글이 놓인 줄의 위쪽. 단위는 CSS px이고 줄의 높이는 24px이다. */
const stories = {
  initial: [[100, 124], [212, 236, 260], [348]],
  changed: [[100, 124, 148, 172], [260, 284, 308], [396]],
};
const [ink, dots] = [[20, 42, 70], [201, 80, 122]];

/** 줄에서 색이 같은 픽셀이 있는 가장 왼쪽과 가장 오른쪽 열 */
function edges({ device }, { scale, origin }, top, color) {
  const found = [];
  for (let x = Math.round(32 * scale); x < Math.round(328 * scale); ++x) {
    for (let y = Math.round(top * scale); y < Math.round((top + 24) * scale); ++y) {
      if (device.getPixel(x, origin + y).slice(0, 3).every((value, i) => Math.abs(value - color[i]) <= 6)) {
        found.push(x / scale);
        break;
      }
    }
  }
  return found.length ? [found[0], found.at(-1)] : undefined;
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 정한 줄까지만 보이고 뒤에 글이 더 있는 소식만 줄임표로 끝난다', () => {
    const place = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const boxes = chrome[state].map(({ box }) => box);
      // 글자가 있는 줄은 픽셀을 비교하지 않는다. 나머지는 상자와 바탕이다.
      const texts = chrome[state].filter(({ baselines }) => baselines.length).map(({ box: [x, y, width, height] }) => [x, y, x + width, y + height]);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, boxes[10][1] + boxes[10][3]], texts, 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 300, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 500_000, String(compared));
      stories[state].forEach((tops, story) => tops.forEach((top, line) => {
        const label = state + ' ' + story + ' ' + line;
        const [letters, ellipsis] = [ink, dots].map(color => edges(screens, place, top, color));
        assert.ok(letters, label);
        const isCut = line === tops.length - 1 && (story === 1 || story === 0 && state === 'initial');
        assert.equal(Boolean(ellipsis), isCut, label);
        // 줄임표는 글자의 뒤에 있고 상자의 너비를 넘지 않는다.
        if (isCut) assert.ok(letters[1] < ellipsis[0] && ellipsis[1] <= 328, label);
      }));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 15, texts: [9, 9], changes: 2, folder: 'c16', platforms: confirmed });
