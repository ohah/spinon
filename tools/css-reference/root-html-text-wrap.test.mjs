import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors, hasColor } from './surface-colors.mjs';
import { textWrapTrees } from './text-wrap-tree-samples.mjs';

const name = 'root-html-text-wrap';
const fixture = 'tests/fixtures/css/c16/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const states = ['initial', 'changed'];
const solid = ['#edf2f7', '#244878', '#a7d6ff', '#90dbc7', '#ffad52'];

// 앱의 글꼴에서 상자마다 보이는 24px 줄. left와 right는 상자의 끝에서 글자까지 남은 너비의 범위이고,
// words는 gap보다 넓은 틈으로 나눈 덩어리의 수다. 빈 줄은 null이다.
const [blue, green, orange] = ['#a7d6ff', '#90dbc7', '#ffad52'];
const [start, clipped, inside] = [[-1, 4], [-1, 3], [0, 72]];
const lines = {
  // keep-all은 다음 낱말이 들어가지 않으면 글자 하나보다 넓은 자리를 남긴다.
  1: [green, { left: start, right: [17, 90] }, { left: start }],
  3: [blue, { left: start, right: inside }, { left: start, right: inside }, null],
  // break-all은 words의 앞부분을 첫 줄에 둔다.
  4: [green, { left: start, gap: 3, words: 3 }, { left: start, gap: 3, words: 1 }, null],
  5: [orange, { left: start, right: clipped }, null, null],
  6: [blue, { left: start, gap: 10, words: 2 }, { left: start, gap: 10, words: 2 }, { left: start, gap: 10, words: 2 }],
  8: [blue, { left: start, right: [17, 90] }, { left: start }, null],
  9: [orange, { left: [18, 24], right: [18, 24] }, null, null],
};
const titles = {
  initial: [blue, { left: start, right: clipped }, null, null],
  changed: [blue, { left: start, right: [0, 16] }, { left: start, right: [0, 16] }, null],
};

const surfaces = Object.fromEntries(states.map(state => {
  const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
  assert.deepEqual([image.width, image.height], [360, 780]);
  const color = (x, y) => '#' + [...image.getPixel(x, y)].slice(0, 3)
    .map(value => value.toString(16).padStart(2, '0')).join('');
  // 마지막 막대까지 비교한다. 앱마다 글꼴과 줄 수가 다르므로 상자에서 글자가 들어갈 줄은 모두 뺀다.
  const bottom = chrome[state].at(-1).box[1] + chrome[state].at(-1).box[3];
  const texts = chrome[state].filter(item => item.texts.length).map(({ box }) => box);
  const hidden = (x, y) => texts.some(([left, top, width, height]) =>
    x >= left && x < left + width && y >= top && y < top + height && (y - top) % 24 >= 1 && (y - top) % 24 < 23);
  return [state, Array.from({ length: bottom + 2 }, (_, y) =>
    Array.from({ length: 360 }, (_, x) => hidden(x, y) ? 'text' : color(x, y)))];
}));

test('줄바꿈 속성과 내용의 모든 조합에 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  // 주소는 한 줄에서 다섯 줄이 되고, 상자와 다른 글자는 그대로다.
  const [before, after] = states.map(state => chrome[state]);
  assert.equal(before.length, 11);
  assert.deepEqual(before.map(item => item.box), after.map(item => item.box));
  assert.deepEqual(before.slice(1), after.slice(1));
  assert.deepEqual([before, after].map(items => items[0].texts.map(([, , width]) => width)),
    [[624], [144, 144, 144, 144, 48]]);

  const samples = JSON.parse(read(references + name + '-cases.json'));
  assert.equal(samples.length, 3840);
  const { contents, wraps, breaks, flows, aligns, directions, sizes, layouts } = chrome;
  const plain = Object.keys(contents).filter(content => !content.startsWith('tree'));
  assert.equal(plain.length, 20);
  // 내용과 세 속성의 모든 조합을 세 번씩 비교한다. 나머지 조건은 돌려 가며 쓴다.
  const pick = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  const combinations = plain.flatMap(content => Object.keys(wraps).flatMap(wrap => Object.keys(breaks)
    .flatMap(word => Object.keys(flows).flatMap(flow => Array(3).fill([content, wrap, word, flow])))))
    .map((keys, turn) => [...keys, pick(aligns, turn / 2),
      ['pre', 'preWrap', 'spaces'].includes(keys[3]) ? 'ltr' : pick(directions, turn / 5),
      pick(sizes, turn * 4), pick(layouts, turn)]);
  assert.deepEqual(samples.filter(s => !s.content.startsWith('tree')).map(s =>
    [s.content, s.wrap, s.word, s.flow, s.align, s.direction, s.size, s.layout]), combinations);
  for (const [field, table] of [['size', sizes], ['layout', layouts], ['content', contents], ['direction', directions]]) {
    assert.deepEqual(new Set(samples.map(s => s[field])), new Set(Object.keys(table)));
  }
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
  const trees = Object.keys(contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => contents[tree]), textWrapTrees(png));
});

test('글자 쌍마다 줄을 나누는지 네 가지 속성값과 세 문맥에서 잰 기록이 있다', () => {
  const [head, ...rows] = read(references + 'line-breaks.txt').toString().trimEnd().split('\n');
  const chars = head.split('\t');
  assert.equal(chars.length, 101);
  assert.equal(new Set(chars).size, 101);
  // 줄마다 공백을 뺀 뒤 글자 100개의 결과를 네 개씩 묶어 적는다.
  assert.deepEqual(rows.map(row => row.split('\t').slice(0, 3)),
    ['normal', 'break-all', 'keep-all', 'strict'].flatMap(mode => ['HH', '한한', '11']
      .flatMap(context => chars.map(before => [mode, context, before]))));
  assert.ok(rows.every(row => /^[0-9a-f]{25}$/.test(row.split('\t')[3])));
});

/** 상자 안의 한 줄에서 글자의 양쪽에 남은 너비와, gap보다 넓은 틈으로 나눈 덩어리의 수를 CSS px로 구한다. 글자가 없으면 null이다. */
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
  if (!inked.length) return null;
  return {
    left: inked[0] / scale - left,
    right: left + width - (inked.at(-1) + 1) / scale,
    words: 1 + inked.filter((x, i) => i > 0 && x - inked[i - 1] - 1 >= gap * scale).length,
  };
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 글자가 속성에 맞는 자리에서 다음 줄로 넘어간다', () => {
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
      assert.ok(compared > 20_000, state + ' ' + compared);
      for (const [index, [color, ...rules]] of Object.entries({ 0: titles[state], ...lines })) {
        const [x, y, width, height] = chrome[state][index].box;
        assert.equal(rules.length, height / 24);
        for (const [line, rule] of rules.entries()) {
          const label = [state, platform, index, line].join(' ');
          const found = ink(image, [x, y + 24 * line, width], color, report.scale, report.origin[1], rule?.gap ?? Infinity);
          if (!rule) {
            assert.equal(found, null, label + ' 빈 줄');
            continue;
          }
          assert.ok(found, label + ' 글자 없음');
          for (const side of ['left', 'right']) {
            if (!rule[side]) continue;
            const [low, high] = rule[side];
            assert.ok(found[side] >= low && found[side] <= high, [label, side, found[side]].join(' '));
          }
          if (rule.words) assert.equal(found.words, rule.words, label + ' 덩어리');
        }
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 14, texts: 9, folder: 'c16' });
