import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors, hasColor } from './surface-colors.mjs';
import { textAlignTrees } from './text-align-tree-samples.mjs';

const name = 'root-html-text-align';
const fixture = 'tests/fixtures/css/c16/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
const states = ['initial', 'changed'];
const solid = ['#edf2f7', '#ffffff', '#244878', '#a7d6ff', '#90dbc7', '#ffad52'];

// 글자가 든 상자와 배경색, 줄마다의 정렬. 줄은 24px이다.
// edge는 왼쪽과 오른쪽 끝을 모두 맞춘 줄, clipped는 왼쪽에서 시작해 오른쪽이 잘린 줄이다.
const [blue, green, orange] = ['#a7d6ff', '#90dbc7', '#ffad52'];
const lines = {
  0: [blue, 'title'], 2: [blue, 'center'], 3: [green, 'center'], 4: [orange, 'center'],
  6: [blue, 'left'], 7: [green, 'center'], 8: [blue, 'right'],
  9: [blue, 'left'], 10: [green, 'center'], 11: [blue, 'right'],
  12: [blue, 'edge'], 13: [green, 'right', 'right'], 15: [blue, 'right'], 16: [green, 'left'], 17: [orange, 'clipped'],
};
const near = (actual, expected, label) => assert.ok(Math.abs(actual - expected) <= 3, label + ' ' + actual);

const surfaces = Object.fromEntries(states.map(state => {
  const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
  assert.deepEqual([image.width, image.height], [360, 780]);
  const color = (x, y) => '#' + [...image.getPixel(x, y)].slice(0, 3)
    .map(value => value.toString(16).padStart(2, '0')).join('');
  // 마지막 막대까지 비교한다. 글꼴이 앱마다 다르므로 글자가 든 줄은 뺀다.
  const bottom = Math.round(chrome[state].at(-1).box[1] + chrome[state].at(-1).box[3]);
  const texts = chrome[state].filter(item => item.texts.length)
    .flatMap(({ box, texts }) => texts.map(([, baseline]) => [box[0], baseline - 19, box[2], 24]));
  const hidden = (x, y) => texts.some(([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height);
  return [state, Array.from({ length: bottom + 2 }, (_, y) =>
    Array.from({ length: 360 }, (_, x) => hidden(x, y) ? 'text' : color(x, y)))];
}));

test('정렬과 공백, 방향의 모든 조합에 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 19);
  // 제목만 가운데로 옮겨지고 상자와 다른 글자는 그대로다.
  const [before, after] = states.map(state => chrome[state]);
  assert.deepEqual(before.map(item => item.box), after.map(item => item.box));
  assert.deepEqual(before.slice(1), after.slice(1));
  const [[left, , width]] = after[0].texts;
  assert.equal(before[0].texts[0][0], 16);
  assert.ok(Math.abs(left - 16 - (304 - width) / 2) < 0.1);

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2904);
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  const { contents, aligns, flows, directions, sizes, layouts } = chrome;
  const plain = Object.keys(contents).filter(content => !content.startsWith('tree'));
  // 내용, 정렬, 공백과 방향의 모든 조합을 세 번씩 비교한다. 크기와 부모 배치는 돌려 가며 쓴다.
  const pick = (table, turn) => Object.keys(table)[turn % Object.keys(table).length];
  const combinations = plain.flatMap(content => Object.keys(aligns).flatMap(align => Object.keys(flows)
    .flatMap(flow => Object.keys(directions).flatMap(direction =>
      Array(3).fill([content, align, flow, direction])))))
    .map((keys, turn) => [...keys, pick(sizes, turn * 4), pick(layouts, turn)]);
  assert.deepEqual(matrix.map(s => [s.content, s.align, s.flow, s.direction, s.size, s.layout]), combinations);
  for (const [field, table] of [['size', sizes], ['layout', layouts], ['content', contents]]) {
    assert.deepEqual(new Set(samples.map(s => s[field])), new Set(Object.keys(table)));
  }
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
  const trees = Object.keys(contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => contents[tree]), textAlignTrees(png));
});

/** 상자 안의 한 줄에서 글자가 시작하기 전과 끝난 뒤에 남은 너비를 CSS px로 구한다. */
function gaps(image, [left, top, width], color, scale, origin) {
  const [first, last] = [left * scale + 1, (left + width) * scale - 1].map(Math.round);
  let [start, end] = [Infinity, -Infinity];
  for (let y = Math.round(origin + (top + 1) * scale); y < origin + (top + 23) * scale; ++y) {
    for (let x = first; x < last; ++x) {
      if (hasColor(image, x, y, color, 40)) continue;
      start = Math.min(start, x);
      end = Math.max(end, x + 1);
    }
  }
  assert.ok(end > start, '글자가 없음');
  return [start / scale - left, left + width - end / scale];
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 글자가 상자의 지정한 쪽에 놓인다', () => {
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
      const compared = compareSolidColors(surfaces[state], solid, image, report.scale, report.origin[1], state);
      assert.ok(compared > 40_000, state + ' ' + compared);
      for (const [index, [color, ...aligns]] of Object.entries(lines)) {
        const { box: [x, y, width, height] } = chrome[state][index];
        const top = y + (height === 36 ? 6 : 0);
        for (const [line, kind] of aligns.entries()) {
          const label = [state, platform, index, line, kind].join(' ');
          const [left, right] = gaps(image, [x, top + 24 * line, width], color, report.scale, report.origin[1]);
          const align = kind === 'title' ? state === 'initial' ? 'left' : 'center' : kind;
          if (align === 'center') near(left, right, label);
          else assert.ok(align === 'right' ? left > 12 : left <= 3, label + ' 왼쪽 ' + left);
          if (align === 'left') assert.ok(right > 12, label + ' 오른쪽 ' + right);
          if (['right', 'edge'].includes(align)) near(right, 0, label);
          if (align === 'clipped') assert.ok(right <= 6, label + ' 오른쪽 ' + right);
        }
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 23, texts: 17, folder: 'c16' });
