import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors, hasColor } from './surface-colors.mjs';
import { textSpacingTrees } from './text-spacing-tree-samples.mjs';

const name = 'root-html-text-spacing';
const fixture = 'tests/fixtures/css/c16/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
const states = ['initial', 'changed'];
const solid = ['#edf2f7', '#ffffff', '#244878', '#a7d6ff', '#90dbc7', '#ffad52'];

// 글자가 든 상자와 배경색, 24px인 줄마다의 자리. 글자마다 옆에 남는 작은 여백은 허용한다.
// left와 right는 상자의 끝에서 글자까지의 거리, tail은 가운데 맞춘 줄 끝에 남은 간격이다.
// words는 gap보다 넓은 틈으로 나눈 덩어리의 수다.
const [blue, green, orange] = ['#a7d6ff', '#90dbc7', '#ffad52'];
const lines = {
  0: [blue, { left: 0 }],
  2: [blue, { tail: 12, gap: 12, words: 2 }], 3: [green, { tail: 0 }], 4: [orange, { tail: 0 }],
  6: [blue, { left: 0, gap: 16, words: 3 }], 7: [green, { right: 8, gap: 8, words: 5 }],
  8: [blue, { left: 0, gap: 12, words: 3 }], 9: [green, { right: -1, gap: 3, words: 1 }],
  10: [blue, { left: 32 }, { left: 0 }], 11: [green, { left: 0 }, { left: 32 }], 12: [blue, { left: 76 }],
  13: [green, { left: 40 }, null, { left: 0 }], 14: [orange, { left: 0 }], 15: [blue, { right: 40 }],
  16: [orange, { tail: 12, gap: 12, words: 3 }],
};
const near = (actual, expected, label) => assert.ok(Math.abs(actual - expected) <= 2.5, label + ' ' + actual);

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

test('간격과 들여쓰기, 내용의 모든 조합에 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 18);
  // 제목은 여섯 글자마다 4px씩 넓어지고 상자와 다른 글자는 그대로다.
  const [before, after] = states.map(state => chrome[state]);
  assert.deepEqual(before.map(item => item.box), after.map(item => item.box));
  assert.deepEqual(before.slice(1), after.slice(1));
  assert.ok(Math.abs(after[0].texts[0][2] - before[0].texts[0][2] - 24) < 0.1);

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2760);
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  const { contents, spacings, indents, aligns, flows, directions, sizes, layouts } = chrome;
  const plain = Object.keys(contents).filter(content => !content.startsWith('tree'));
  // 내용, 간격과 들여쓰기의 모든 조합을 두 번씩 비교한다. 나머지 조건은 돌려 가며 쓴다.
  const pick = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  const combinations = plain.flatMap(content => Object.keys(spacings).flatMap(spacing => Object.keys(indents)
    .flatMap(indent => Array(2).fill([content, spacing, indent]))))
    .map((keys, turn) => [...keys, pick(aligns, turn), pick(flows, turn / 4), pick(directions, turn / 3),
      pick(sizes, turn * 4), pick(layouts, turn)]);
  assert.deepEqual(matrix.map(s =>
    [s.content, s.spacing, s.indent, s.align, s.flow, s.direction, s.size, s.layout]), combinations);
  for (const [field, table] of [['size', sizes], ['layout', layouts], ['content', contents]]) {
    assert.deepEqual(new Set(samples.map(s => s[field])), new Set(Object.keys(table)));
  }
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
  const trees = Object.keys(contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => contents[tree]), textSpacingTrees(png));
});

/** 상자 안의 한 줄에서 글자의 양쪽에 남은 너비와, gap보다 넓은 틈으로 나눈 덩어리의 수를 CSS px로 구한다. */
function ink(image, [left, top, width], color, scale, origin, gap) {
  const [first, last] = [left * scale + 1, (left + width) * scale - 1].map(Math.round);
  const inked = [];
  for (let x = first; x < last; ++x) {
    for (let y = Math.round(origin + (top + 1) * scale); y < origin + (top + 23) * scale; ++y) {
      if (hasColor(image, x, y, color, 40)) continue;
      inked.push(x);
      break;
    }
  }
  assert.ok(inked.length > 0, '글자가 없음');
  return {
    left: inked[0] / scale - left,
    right: left + width - (inked.at(-1) + 1) / scale,
    words: 1 + inked.filter((x, i) => i > 0 && x - inked[i - 1] - 1 >= gap * scale).length,
  };
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 글자의 간격과 첫 줄의 자리가 지정한 값과 같다', () => {
    const android = platform === 'android';
    const titles = states.map(state => {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      const compared = compareSolidColors(surfaces[state], solid, image, report.scale, report.origin[1], state);
      assert.ok(compared > 30_000, state + ' ' + compared);
      const measure = (index, line, gap = Infinity) => {
        const { box: [x, y, width, height] } = chrome[state][index];
        const top = y + (height === 36 ? 6 : 0) + 24 * line;
        return ink(image, [x, top, width], lines[index][0], report.scale, report.origin[1], gap);
      };
      for (const [index, [, ...expected]] of Object.entries(lines)) {
        for (const [line, rule] of expected.entries()) {
          if (!rule) continue;
          const label = [state, platform, index, line].join(' ');
          const { left, right, words } = measure(index, line, rule.gap);
          if ('left' in rule) near(left, rule.left, label + ' 왼쪽');
          if ('right' in rule) near(right, rule.right, label + ' 오른쪽');
          if ('tail' in rule) near(right - left, rule.tail, label + ' 줄 끝');
          if ('words' in rule) assert.equal(words, rule.words, label + ' 덩어리');
        }
      }
      return measure(0, 0);
    });
    // 제목의 첫 글자는 그대로 있고 마지막 글자는 앞선 다섯 글자의 간격만큼 움직인다.
    near(titles[1].left, titles[0].left, platform + ' 제목');
    near(titles[0].right - titles[1].right, 20, platform + ' 제목');
  });
}

checkMobileRuns({ name, chrome, boxes: 23, texts: 17, folder: 'c16' });
