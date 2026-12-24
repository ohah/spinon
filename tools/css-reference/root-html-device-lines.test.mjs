import assert from 'node:assert/strict';
import { test } from 'node:test';
import { loadScreens, platforms } from './device-pixels.mjs';
import { cards, cell, contents, heights, hitSizes, samples, scales, sizes, styleSheet } from './device-text-samples.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-device-lines';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('본문의 글자 크기를 바꾸면 Chrome에서 아래의 상자가 함께 내려간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 11);
  const moved = chrome.initial.map(({ box }, i) => chrome.changed[i].box[1] - box[1]);
  assert.deepEqual(moved.map(Math.round), [0, 0, 0, 0, 13, 26, 26, 26, 26, 26, 26]);
});

test('배율을 정해 잰 조건이 생성기의 결과와 같다', () => {
  const lines = JSON.parse(read(references + 'device-line-positions.json'));
  assert.match(lines.agent, /Chrome\/159\./);
  assert.deepEqual([lines.contents, lines.heights, lines.sizes], [contents, heights, sizes]);
  assert.deepEqual(lines.cases.map(({ rows, ...sample }) => sample), samples);
  assert.deepEqual(lines.hits.map(({ scale, sizes }) => [scale, sizes]), scales.map(scale => [scale, hitSizes]));
  for (const scale of scales) {
    const pixels = JSON.parse(read(references + 'device-text-pixels-' + scale + '.json'));
    assert.deepEqual([pixels.scale, pixels.cell, pixels.style], [scale, cell, styleSheet]);
    assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  }
});

/** 두 화면에서 같은 자리를 같은 방법으로 읽는다. */
function reader(image, origin, scale) {
  const color = (x, y) => [...image.getPixel(x, origin + y)].slice(0, 3);
  const range = (from, to) => Array.from({ length: Math.round(to * scale) - Math.round(from * scale) }, (_, i) => Math.round(from * scale) + i);
  /** 영역에서 조건에 맞는 픽셀이 차지하는 `[왼쪽, 위, 오른쪽, 아래]` */
  const bounds = ([left, top, right, bottom], matches) => {
    const found = range(top, bottom).flatMap(y => range(left, right).filter(x => matches(color(x, y))).map(x => [x, y]));
    assert.ok(found.length > 0);
    const [xs, ys] = [0, 1].map(i => found.map(point => point[i]));
    return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
  };
  return { color, range, bounds };
}
/** 한 줄로 놓인 문단과 항목의 `[왼쪽, 위, 높이]`. 단위는 CSS px이다. */
function textLines(body) {
  const heights = [36.4, 28, body, body, 21, 20, 16.8, 22.5, 22.5];
  // 본문 앞에는 바깥과 안쪽 여백이 있고 뒤에도 같은 여백이 있다.
  const gaps = [16, 0, 24, 0, 0, 0, 0, 24, 0];
  let top = 0;
  return heights.map((height, i) => {
    top += gaps[i];
    const line = [i < 2 ? 16 : i < 7 ? 32 : 40, top, height];
    top += height;
    return line;
  });
}
const isInk = ([red]) => red < 120;
const isMark = color => color.join() === '144,219,199';

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 글줄과 배경, 밑줄, 목록의 점이 같은 배율의 Chrome과 같은 픽셀에 놓인다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const [device, reference] = [reader(screens.device, origin, scale), reader(screens.chrome, 0, scale)];
      const lines = textLines(state === 'initial' ? 24 : 30.6);
      const [first, second] = lines.slice(2);
      const items = lines.slice(7);
      // 첫 글자의 세로획은 기준선에서 끝난다.
      const ends = ({ bounds }) => lines.map(([x, y, height], i) => bounds([x + 1, y, x + (i < 2 ? 7 : 3.4), y + height], isInk)[3]);
      assert.deepEqual(ends(device), ends(reference), state);
      const mark = ({ bounds }) => bounds([first[0], first[1], 340, first[1] + first[2]], isMark);
      assert.deepEqual(mark(device), mark(reference), state);
      // 밑줄은 글자보다 길게 이어진 어두운 줄이다.
      const underline = ({ color, range }) => range(second[1], second[1] + second[2]).filter(y => {
        const inks = range(second[0] + 38, second[0] + 78).filter(x => isInk(color(x, y)));
        return inks.length > 38 * scale * 0.95;
      });
      assert.ok(underline(reference).length > 0);
      assert.deepEqual(underline(device), underline(reference), state);
      const dots = ({ bounds }) => items.map(([x, y, height]) => bounds([x - 16, y, x - 4, y + height], isInk));
      assert.deepEqual(dots(device), dots(reference), state);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 14, texts: 12, images: 0, folder: 'c15', platforms: confirmed });
