import assert from 'node:assert/strict';
import { test } from 'node:test';
import { elementContents, elementSamples, elementTrees } from './element-samples.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors, hasColor, inkInLine } from './surface-colors.mjs';

const name = 'root-html-elements';
const fixture = 'tests/fixtures/css/c04/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const states = ['initial', 'changed'];
const solid = ['#edf2f7', '#244878', '#a7d6ff', '#90dbc7', '#ffad52'];
// 글자는 상자의 왼쪽 끝에서 240px 안에 들어간다. 나머지 자리의 배경색은 Chrome과 비교한다.
const textWidth = 240;

const [blue, green, orange] = ['#a7d6ff', '#90dbc7', '#ffad52'];
// 글자가 있는 상자의 배경색과 줄 높이. 숨긴 상자는 두 상태에서 하나씩 빠진다.
const labels = {
  h1: [blue, 40], date: [blue, 24], notice: [orange, 24], distance: [green, 24], quote: [blue, 24], caption: [orange, 24],
  term: [blue, 24], description: [orange, 24], code: [green, 24], address: [blue, 24],
};
const shown = {
  initial: Object.keys(labels).filter(label => label !== 'notice'),
  changed: Object.keys(labels).filter(label => label !== 'address'),
};
const textBoxes = state => {
  const boxes = chrome[state].filter(item => item.baselines.length).map(({ box }) => box);
  assert.equal(boxes.length, shown[state].length);
  return boxes.map((box, i) => [shown[state][i], box]);
};

const surfaces = Object.fromEntries(states.map(state => {
  const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
  assert.deepEqual([image.width, image.height], [360, 780]);
  const color = (x, y) => '#' + [...image.getPixel(x, y)].slice(0, 3)
    .map(value => value.toString(16).padStart(2, '0')).join('');
  const bottom = Math.floor(chrome[state].at(-1).box[1] + chrome[state].at(-1).box[3]);
  const hidden = (x, y) => textBoxes(state).some(([, [left, top, , height]]) =>
    x >= left && x < left + textWidth && y >= top + 1 && y < top + height - 1);
  return [state, Array.from({ length: bottom }, (_, y) =>
    Array.from({ length: 360 }, (_, x) => hidden(x, y) ? 'text' : color(x, y)))];
}));

test('지원하는 요소를 서로 하나씩 넣은 모든 조합에 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  // 알림이 나타나면 아래의 상자가 40px 내려가고, 연락처가 사라진 자리로 막대가 올라온다.
  const [before, after] = states.map(state => chrome[state].map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [15, 15]);
  assert.deepEqual(after.slice(0, 3), before.slice(0, 3));
  assert.deepEqual(after[3], [16, 122.875, 328, 24]);
  assert.deepEqual(after.slice(4, 14), before.slice(3, 13).map(([x, y, ...size]) => [x, y + 40, ...size]));
  assert.deepEqual([before[14], after[14]], [[16, 423.875, 328, 6], [16, 439.875, 328, 6]]);

  // 같은 시드로 만든 내용과 조건이 저장한 것과 같고, 10px 이하인 글자가 있는 조건만 빠졌다.
  const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
  const contents = elementContents();
  const trees = Object.fromEntries(elementTrees(png).map((html, i) => ['tree' + i, html]));
  assert.deepEqual(chrome.contents, { ...contents, ...trees });
  const { sizes, layouts, samples } = elementSamples(contents, trees);
  assert.deepEqual([chrome.sizes, chrome.layouts], [sizes, layouts]);
  const key = sample => [sample.tag, sample.content, sample.size, sample.layout].join(' ');
  const cases = JSON.parse(read(references + name + '-cases.json'));
  const kept = new Set(cases.map(key));
  assert.deepEqual([samples.length, cases.length, kept.size], [2116, 2102, 2102]);
  assert.deepEqual(samples.filter(sample => kept.has(key(sample))).map(key), cases.map(key));
  assert.ok(cases.every(({ fonts }) => fonts.every(([, , size]) => size > 10)));
  assert.deepEqual(samples.filter(sample => !kept.has(key(sample))).map(({ content }) => content), [
    'h6-pre', 'pre-h6', 'abbr-tt', 'b-samp', 'samp-kbd', 'small-code', 'tt-i', 'font40small', 'font44pre', 'font44code',
    'font44small', 'font47small', 'font48small', 'font49small',
  ]);
});

/** 글자의 위쪽 끝과 아래쪽 끝에서 획의 가운데가 놓인 열을 물리 픽셀로 구한다. */
function strokes(image, [first, last], [top, bottom], color) {
  const rows = [];
  for (let y = top; y < bottom; ++y) {
    const inked = [];
    for (let x = first; x < last; ++x) if (!hasColor(image, x, y, color, 100)) inked.push(x);
    if (inked.length) rows.push((inked[0] + inked.at(-1)) / 2);
  }
  assert.ok(rows.length > 10, '글자 없음');
  return [rows[1], rows.at(-2)];
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 요소마다 기본 여백과 글꼴로 보이고 숨긴 요소는 자리를 차지하지 않는다', () => {
    const android = platform === 'android';
    for (const state of states) {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      const { scale, origin: [, origin] } = report;
      const compared = compareSolidColors(surfaces[state], solid, image, scale, origin, state);
      assert.ok(compared > 60_000, state + ' ' + compared);

      const found = {};
      for (const [label, [x, y, width, height]] of textBoxes(state)) {
        const [color, line] = labels[label];
        found[label] = Array.from({ length: height / line }, (_, i) =>
          inkInLine(image, [x, y + line * i, width, line], color, scale, origin, 3));
        for (const [i, ink] of found[label].entries()) {
          assert.ok(ink, [state, label, '글자 없음'].join(' '));
          // 코드의 둘째 줄만 공백 두 개만큼 들어간다.
          const [start, end] = label === 'code' && i === 1 ? [12, 20] : [-1, 4];
          assert.ok(ink.left >= start && ink.left <= end, [state, label, ink.left].join(' '));
          assert.ok(ink.right >= width - textWidth, [state, label, ink.right].join(' '));
        }
      }
      // 제목은 문단보다 두 배 크다. 고정폭 글꼴이면 글자 수가 같은 두 줄의 끝이 같다.
      const wide = ([{ left, right }], width) => width - left - right;
      assert.ok(wide(found.h1, 312) > 1.5 * wide(found.quote, 248) * 4 / 11);
      const [first, second] = found.code;
      assert.ok(Math.abs(first.right - second.right) < 0.7, [state, first.right, second.right].join(' '));

      // 그림 설명의 A는 var라서 오른쪽으로 기운다.
      const [, letter, ...rest] = found.caption[0].words;
      assert.equal(rest.length, 1);
      const [, y] = textBoxes(state).find(([label]) => label === 'caption')[1];
      const rows = [y + 1, y + 23].map(value => Math.round(origin + value * scale));
      const [apex, base] = strokes(image, letter, rows, orange);
      assert.ok(apex - base > scale, [state, 'A', apex, base].join(' '));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 18, texts: 10, changes: 2, folder: 'c04' });
