import assert from 'node:assert/strict';
import { test } from 'node:test';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { contents, lineBreakSamples, lineBreakTrees } from './line-break-element-samples.mjs';
import { hasColor } from './surface-colors.mjs';

const name = 'root-html-line-break';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const [blue, green, navy] = ['#a7d6ff', '#90dbc7', '#244878'];
const LINE = 28;

test('줄바꿈을 넣으면 Chrome에서 뒤의 상자가 한 줄만큼 내려간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const boxes = state => chrome[state].map(({ box }) => box);
  assert.deepEqual(boxes('initial').map(([, y, , height]) => [y, height]), [[16, 92], [120, 92], [224, 6]]);
  assert.deepEqual(boxes('changed').map(([, y, , height]) => [y, height]), [[16, 92 + LINE], [120 + LINE, 92], [224 + LINE, 6]]);
});

test('비교한 조건이 생성기의 결과와 같다', () => {
  const trees = Object.fromEntries(lineBreakTrees().map((html, i) => ['tree' + i, html]));
  const { samples, ...tables } = lineBreakSamples(trees);
  assert.deepEqual(chrome.contents, { ...contents, ...trees });
  for (const [key, table] of Object.entries(tables)) assert.deepEqual(chrome[key], table);
  const cases = JSON.parse(read(references + name + '-cases.json'));
  assert.equal(cases.length, 1492);
  assert.deepEqual(cases.map(({ tag, content, flow, align, direction, size, layout }) =>
    ({ tag, content, flow, align, direction, size, layout })), samples);
  // 마지막 줄바꿈은 줄을 더하지 않는다.
  const height = content => cases.find(item => item.content === content && item.size === 'auto' && item.layout === 'block').box[3];
  assert.deepEqual(['only', 'twice', 'last', 'lastTwice', 'between'].map(height), [28, 56, 28, 56, 56]);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 줄마다 글자가 있고 뒤의 상자가 한 줄만큼 내려간다', () => {
    const android = platform === 'android';
    const scale = android ? 2.625 : 3;
    const origin = android ? 128 : 186;
    const [before, after] = ['initial', 'changed'].map(state => {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, origin]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      return image;
    });
    const row = y => origin + Math.round(y * scale);
    const column = x => Math.round(x * scale);
    // 글자가 없는 왼쪽 여백에서 상자의 위아래 끝을 읽는다.
    const band = (image, color) => runs(row(0), row(320), y => hasColor(image, column(20), y, color));
    // 한 줄에서 배경과 색이 다른 마지막 열. 글자가 없으면 0이다.
    const inkEnd = (image, background, top) => {
      let end = 0;
      for (let y = row(top); y < row(top + LINE); ++y) {
        for (let x = column(24); x < column(340); ++x) if (!hasColor(image, x, y, background)) end = Math.max(end, x / scale);
      }
      return end;
    };
    for (const [image, state] of [[before, 'initial'], [after, 'changed']]) {
      for (const [i, color] of [blue, green, navy].entries()) {
        const [, y, , height] = chrome[state][i].box;
        const found = band(image, color);
        assert.equal(found.length, 1, [platform, state, color].join(' '));
        near(found[0][0], row(y));
        near(found[0][1], row(y + height));
      }
    }
    const lines = (image, background, top, count) => Array.from({ length: count }, (_, i) => inkEnd(image, background, top + i * LINE));
    const [first, second, floor] = lines(before, blue, 20, 3);
    const changed = lines(after, blue, 20, 4);
    // 앞의 두 줄은 그대로다. 셋째 줄에는 층만 남고 이름이 넷째 줄로 간다.
    assert.deepEqual(changed.slice(0, 2), [first, second]);
    assert.ok(first > second && second > floor && floor > changed[2] && changed[3] > changed[2]);
    // 줄바꿈 뒤의 공백은 사라져서 이름이 줄의 처음에서 시작한다.
    assert.ok(changed[2] - 28 + changed[3] - 28 < floor - 28);
    // 줄바꿈을 두 번 하면 사이에 빈 줄이 생긴다. 마지막 줄바꿈은 줄을 더하지 않는다.
    for (const [image, top] of [[before, 124], [after, 124 + LINE]]) {
      const [above, empty, below] = lines(image, green, top, 3);
      assert.ok(above > 28 && below > 28 && empty === 0, [platform, above, empty, below].join(' '));
    }
    // 배율이 정수이면 뒤의 상자와 글자는 같은 모양으로 내려간다.
    if (!android) {
      for (let y = row(120); y < row(258); ++y) {
        for (let x = 0; x < before.width; ++x) assert.deepEqual(before.getPixel(x, y), after.getPixel(x, y + LINE * scale));
      }
    }
  });
}

// 요소를 만들기만 하면 렌더 트리는 바뀌지 않는다.
checkMobileRuns({ name, chrome, boxes: 6, texts: 3, changes: 2, treeChanges: 1, folder: 'c15' });
