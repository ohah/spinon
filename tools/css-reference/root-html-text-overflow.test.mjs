import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cardStyle, cell, hidesText, scale as phoneScale, scaledCards, shortenedCards, step } from './text-overflow-samples.mjs';

const name = 'root-html-text-overflow';
const fixture = 'tests/fixtures/css/c16/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('목록을 좁혀도 줄의 높이와 글의 자리는 그대로이고 제목의 너비만 줄어든다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(items => items.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [15, 15]);
  const [narrower, moved] = [[1, 2, 4, 6, 8, 10, 12], [5, 9, 14]];
  before.forEach(([x, y, width, height], i) => {
    const [left, less] = moved.includes(i) ? [92, 0] : [0, narrower.includes(i) ? 92 : 0];
    assert.deepEqual(after[i], [x - left, y, width - less, height], String(i));
  });
});

test('비교한 카드가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read(references + 'text-overflow.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  const cards = shortenedCards();
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.equal(cards.length, 308);
  assert.equal(cards.filter(hidesText).length, 3);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 5);
  const phone = JSON.parse(read(references + 'text-overflow-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
});

/** 제목 줄의 위와 아래, 상태마다 제목이 끝나는 자리. 단위는 CSS px이다. */
const rows = [[70, 98], [126, 154], [182, 210]];
const right = { initial: 293, changed: 201 };
const [ink, dots, tag] = [[20, 42, 70], [201, 80, 122], [144, 219, 199]];

/** 줄에서 색이 같은 픽셀이 있는 열 */
function columns({ device }, { scale, origin }, [top, bottom], color, end) {
  const found = [];
  for (let x = Math.round(64 * scale); x < Math.round((end + 4) * scale); ++x) {
    for (let y = Math.round(top * scale); y < Math.round(bottom * scale); ++y) {
      if (device.getPixel(x, origin + y).slice(0, 3).every((value, i) => Math.abs(value - color[i]) <= 6)) {
        found.push(x / scale);
        break;
      }
    }
  }
  return found;
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 넘친 제목만 줄임표로 끝나고, 들어가지 않는 표시는 숨는다', () => {
    const place = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const [narrow, end] = [state === 'changed', right[state]];
      const hidden = [[16, 16, 140, 48], ...rows.map(([top, bottom]) => [64, top, end + 47, bottom])];
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 222], hidden, 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 300, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 300_000, String(compared));
      rows.forEach((row, i) => {
        const [letters, ellipsis, mark] = [ink, dots, tag].map(color => columns(screens, place, row, color, end));
        const isShortened = i === 1 || i === 2 && narrow;
        assert.ok(letters.length > 0, state + ' ' + i);
        assert.equal(ellipsis.length > 0, isShortened, state + ' ' + i);
        // 줄임표는 글자의 뒤에 있고 제목의 너비를 넘지 않는다.
        if (isShortened) assert.ok(letters.at(-1) < ellipsis[0] && ellipsis.at(-1) <= end, state + ' ' + i);
        assert.equal(mark.length > 0, i === 2 && !narrow, state + ' ' + i);
      });
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 18, texts: [8, 9], folder: 'c16', platforms: confirmed });
