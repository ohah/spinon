import assert from 'node:assert/strict';
import { test } from 'node:test';
import { borderSamples, borderScales, borderWidths, cell, edgeBoxes } from './border-samples.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { contents, horizontalRuleSamples } from './horizontal-rule-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-border-shapes';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('화살표를 뒤집어도 Chrome의 상자는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual(chrome.initial.map(({ box }) => box), [
    [16, 16, 328, 68], [16, 92, 328, 2], [16, 102, 328, 48], [40, 150, 24, 24], [16, 174, 328, 40],
  ]);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 조건이 생성기의 결과와 같다', () => {
  const { samples, ...tables } = horizontalRuleSamples();
  assert.deepEqual(chrome.contents, contents);
  for (const [key, table] of Object.entries(tables)) assert.deepEqual(chrome[key], table);
  const cases = JSON.parse(read(references + name + '-cases.json'));
  assert.equal(cases.length, 308);
  assert.deepEqual(cases.map(({ tag, content, align, direction, size, layout }) =>
    ({ tag, content, align, direction, size, layout })), samples);
  const pixels = JSON.parse(read(references + 'border-pixels.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual(pixels.cell, cell);
  assert.deepEqual(pixels.borderWidths, borderWidths);
  assert.deepEqual(pixels.widths.map(({ scale }) => scale), borderScales);
  assert.deepEqual(pixels.boxes, edgeBoxes());
  assert.equal(pixels.edges.length, 144);
  assert.equal(pixels.cases.length, 1124);
  assert.deepEqual(pixels.cases.map(({ pixels, ...sample }) => sample), borderSamples());
  for (const { pixels: rows } of pixels.cases) {
    assert.equal(rows.reduce((sum, [count]) => sum + count, 0), cell[1]);
    for (const [, runs] of rows) assert.equal(runs.reduce((sum, value, i) => sum + (i % 2 ? 0 : value), 0), cell[0]);
  }
});

/**
 * 테두리의 너비를 픽셀 단위로 내림한 화면에서 상자가 놓이는 자리. `width`는 가장 넓은 테두리이고,
 * `text`는 글자가 있는 안쪽이다. 글자는 플랫폼마다 글꼴이 달라서 비교하지 않는다.
 */
function layout(scale) {
  const border = width => Math.floor(width * scale) / scale;
  let y = 16;
  const place = (left, right, content, [top, side, bottom], start = side) => {
    const box = [left, y, right, y + border(top) + content + border(bottom)];
    const width = border(Math.max(top, side, bottom, start));
    y = box[3];
    return { box, width, text: content && [left + border(start), box[1] + border(top), right - border(side), y - border(bottom)] };
  };
  const figure = place(16, 344, 44, [12, 12, 12]);
  y += 8;
  const rule = place(16, 344, 0, [1, 1, 1]);
  y += 8;
  const paragraph = place(16, 344, 36, [6, 6, 6]);
  const arrow = place(40, 40 + 2 * border(12), 0, [12, 12, 12]);
  return [figure, rule, paragraph, arrow, place(16, 344, 36, [2, 2, 2], 14)];
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 테두리의 픽셀이 같은 배율의 Chrome과 같다', () => {
    const android = platform === 'android';
    const scale = android ? 2.625 : 3;
    const origin = android ? 128 : 186;
    const load = path => decodeRgbaPng(read(proof + path));
    for (const state of ['initial', 'changed']) {
      const report = JSON.parse(read(proof + state + '/' + platform + '.json'));
      assert.equal(report.captureSha256, sha(read(proof + state + '/' + platform + '.png')));
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, origin]);
      const image = load(state + '/' + platform + '.png');
      const expected = load('chrome-' + state + (android ? '-2.625' : '') + '.png');
      assert.deepEqual([image.width, image.height], report.screen);
      const px = value => Math.round(value * scale);
      const boxes = layout(scale);
      const hidden = boxes.flatMap(({ text }) => text ? [text.map(px)] : []);
      let compared = 0;
      const blended = [];
      for (let y = px(10); y < px(boxes.at(-1).box[3]); ++y) {
        for (let x = px(10); x < px(350); ++x) {
          if (hidden.some(([left, top, right, bottom]) => x >= left && x < right && y >= top && y < bottom)) continue;
          const [a, b] = [image.getPixel(x, origin + y), expected.getPixel(x, y)];
          const difference = Math.max(...[0, 1, 2].map(i => Math.abs(a[i] - b[i])));
          ++compared;
          if (difference > 3) blended.push([x, y, difference]);
        }
      }
      // 두 색을 나누는 대각선의 픽셀만 다르다. Chrome은 이 픽셀을 네 단계로 섞는다.
      const onDiagonal = ([x, y]) => boxes.some(({ box: [left, top, right, bottom], width }) => {
        const across = Math.min(x + 1 - px(left), px(right) - x);
        const down = Math.min(y + 1 - px(top), px(bottom) - y);
        return across > 0 && down > 0 && across <= px(width) + 1 && down <= px(width) + 1;
      });
      assert.ok(blended.every(onDiagonal), [platform, state, JSON.stringify(blended.filter(pixel => !onDiagonal(pixel)).slice(0, 5))].join(' '));
      assert.ok(blended.length < 320 && blended.every(([, , difference]) => difference < 80),
        [platform, state, blended.length, Math.max(...blended.map(pixel => pixel[2]))].join(' '));
      assert.ok(compared > 150_000);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 8, texts: 4, folder: 'c22' });
