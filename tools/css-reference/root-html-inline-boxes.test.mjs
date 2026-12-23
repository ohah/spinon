import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, runs, sha } from './flex-grid-width-checks.mjs';
import { decorations, inlineBoxContents, inlineBoxSamples, inlineBoxTrees } from './inline-box-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors, hasColor } from './surface-colors.mjs';

const name = 'root-html-inline-boxes';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const states = ['initial', 'changed'];
const [page, navy, blue, mint, orange, yellow] = ['#edf2f7', '#244878', '#a7d6ff', '#90dbc7', '#ffad52', '#ffff00'];

const surfaces = Object.fromEntries(states.map(state => {
  const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
  assert.deepEqual([image.width, image.height], [360, 780]);
  const color = (x, y) => '#' + [...image.getPixel(x, y)].slice(0, 3)
    .map(value => value.toString(16).padStart(2, '0')).join('');
  const [, y, , height] = chrome[state].at(-1).box;
  const texts = chrome[state].filter(item => item.baselines.length).map(({ box }) => box);
  const hidden = row => texts.some(([, top, , height]) => row > top && row < top + height - 1);
  return [state, Array.from({ length: y + height }, (_, y) =>
    Array.from({ length: 360 }, (_, x) => hidden(y) && x >= 16 && x < 344 ? 'text' : color(x, y)))];
}));

test('인라인 상자의 자리와 줄 나눔에 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  // 안쪽 여백을 넓히면 첫 줄의 글자가 밀려나고, 문단의 크기는 그대로다.
  const [before, after] = states.map(state => chrome[state]);
  assert.deepEqual(before.map(({ box }) => box), after.map(({ box }) => box));
  assert.deepEqual(before.slice(0, 2), after.slice(0, 2));
  assert.deepEqual([before, after].map(items => items[2].inlines[0].map(([, , width]) => width)),
    [[219.922, 141.047], [208.484, 204.484]]);

  const contents = inlineBoxContents();
  const trees = Object.fromEntries(inlineBoxTrees().map((html, i) => ['tree' + i, html]));
  assert.deepEqual(chrome.contents, { ...contents, ...trees });
  const { samples, ...tables } = inlineBoxSamples(contents, trees);
  for (const [key, table] of Object.entries(tables)) assert.deepEqual(chrome[key], table);
  const cases = JSON.parse(read(references + name + '-cases.json'));
  assert.equal(cases.length, 2232);
  const keys = ['tag', 'content', 'flow', 'align', 'direction', 'size', 'layout'];
  const pick = sample => keys.map(key => sample[key]);
  assert.deepEqual(cases.map(pick), samples.map(pick));
  assert.equal(Object.keys(contents).length, Object.keys(decorations).length * 14);
  assert.equal(cases.filter(({ inlines }) => inlines.length).length, 2123);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 배경과 테두리가 글자를 감싸고 줄이 바뀐 쪽은 열려 있다', () => {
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
      const compared = compareSolidColors(surfaces[state], [page, navy, blue], image, scale, origin, state);
      assert.ok(compared > 15_000, [state, compared].join(' '));

      // CSS px로 나타낸 범위에서 한 색이 이어지는 구간을 찾는다.
      const px = value => Math.round(value * scale);
      const css = ranges => ranges.map(range => range.map(value => value / scale));
      const across = (y, color, [from, to] = [16, 344]) =>
        css(runs(px(from), px(to), x => hasColor(image, x, origin + px(y), color)));
      const down = (x, color, [from, to]) =>
        css(runs(px(from), px(to), y => hasColor(image, px(x), origin + y, color)));
      const near = (actual, expected, label) =>
        assert.ok(Math.abs(actual - expected) <= 0.5, [state, label, actual, expected].join(' '));
      const [first, second, third] = chrome[state].map(({ box }) => box[1]);

      // mark는 문단의 왼쪽 끝에서 시작하고 줄보다 낮다.
      const parts = down(16.5, yellow, [first, first + 28]);
      const mark = [parts[0][0], parts.at(-1)[1]];
      assert.ok(mark[0] > first + 2 && mark[1] < first + 26 && mark[1] - mark[0] >= 15);
      const highlighted = across(mark[1] - 0.5, yellow);
      near(highlighted[0][0], 16, 'mark 왼쪽');
      assert.ok(highlighted.at(-1)[1] < 80);

      // 꼬리표 세 개는 4px씩 떨어져 있고, 테두리 2px 안쪽이 모두 배경색이다.
      const frames = down(26, navy, [second, second + 28]);
      assert.equal(frames.length, 2, state + ' 위아래 테두리');
      for (const [from, to] of frames) near(to - from, 2, '테두리 두께');
      const tags = across(frames[0][0] + 1, navy);
      assert.equal(tags.length, 3);
      near(tags[0][0], 16, '첫 꼬리표');
      for (const [i, [left, right]] of tags.entries()) {
        if (i) near(left - tags[i - 1][1], 4, '꼬리표 사이');
        const inside = across(frames[1][0] - 1, mint, [left, right]);
        assert.equal(inside.length, 1);
        near(inside[0][0], left + 2, '왼쪽 테두리 안쪽');
        near(inside[0][1], right - 2, '오른쪽 테두리 안쪽');
      }

      // 강조한 글은 첫 줄의 왼쪽에만 테두리가 있고, 여백은 처음과 끝에만 있다.
      const padding = state === 'initial' ? 6 : 24;
      const [bar] = across(third + 14, navy, [80, 200]).filter(([from, to]) => to - from > 3);
      near(bar[1] - bar[0], 4, '왼쪽 테두리');
      const ink = (y, [from, to]) => {
        const inked = [];
        for (let x = px(from) + 1; x < px(to) - 1; ++x) {
          for (let row = px(y); row < px(y + 24); ++row) {
            if ([orange, blue, navy].some(color => hasColor(image, x, origin + row, color, 40))) continue;
            inked.push(x / scale);
            break;
          }
        }
        return [inked[0], inked.at(-1)];
      };
      const [begin] = ink(third + 2, [bar[1], 344]);
      assert.ok(begin - bar[1] >= padding - 0.5 && begin - bar[1] <= padding + 2.5, [state, begin, bar].join(' '));
      const tail = across(third + 48.5, orange);
      near(tail[0][0], 16, '둘째 줄');
      assert.equal(across(third + 42, navy).length, 0);
      const last = tail.at(-1)[1];
      const [, finish] = ink(third + 30, [16, last]);
      assert.ok(last - finish >= padding - 0.5 && last - finish <= padding + 3, [state, last, finish].join(' '));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 7, texts: 4, folder: 'c15' });
