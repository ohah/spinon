import assert from 'node:assert/strict';
import { test } from 'node:test';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'button-content-alignment';
const fixture = 'tests/fixtures/css/c14/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
// 기준 좌표에서 글자를 가진 버튼과 블록, 안쪽 블록, 표식의 순서다.
const cards = [1, 4, 5, 8, 10, 12, 13, 16, 17, 19, 20, 22, 24];
const blocks = [5, 17];
const parts = [9, 14, 23];
const marks = [2, 6];
const korean = 20;
const colors = {
  border: [36, 72, 120], ink: [20, 42, 70], mark: [255, 173, 82],
  button: [167, 214, 255], part: [144, 219, 199],
};

test('버튼의 내용, 높이, 부모 배치마다 Chrome 기준이 한 번씩 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 26);
  assert.deepEqual(chrome.initial[1], { box: [16, 16, 84, 60], baselines: [51] });
  assert.deepEqual(chrome.changed[1], { box: [16, 16, 84, 84], baselines: [63] });
  assert.equal(chrome.changed[25].box[1] - chrome.initial[25].box[1], 24);

  const samples = JSON.parse(read(reference + '-cases.json'));
  const values = new Map(samples.map(sample => [
    [sample.tag, sample.display, sample.content, sample.size, sample.layout].join('/'), sample,
  ]));
  assert.equal(samples.length, 1150);
  assert.equal(values.size, samples.length);
  for (const [key, table] of [['content', 'contents'], ['size', 'sizes'], ['layout', 'layouts']]) {
    assert.deepEqual(new Set(samples.map(s => s[key])), new Set(Object.keys(chrome[table])));
  }
  const baselines = key => values.get(key).baselines;
  // 버튼은 남은 높이를 위아래로 나누고, 블록과 Flex 버튼은 위에서 시작한다.
  assert.deepEqual(baselines('button/block/text/tall/block'), [50]);
  assert.deepEqual(baselines('div/block/text/tall/block'), [23]);
  assert.deepEqual(baselines('button/flex/text/tall/block'), [23]);
  assert.deepEqual(baselines('button/flex;flex-wrap:wrap/text/tall/block'), [23]);
  // 내용이 넘치면 버튼도 위에서 시작한다.
  assert.deepEqual(baselines('button/block/blocks/short/block'), baselines('button/block/blocks/auto/block'));
  // 남은 높이가 홀수면 반 픽셀을 유지한다.
  assert.deepEqual(baselines('button/block/text/odd/block'), [50.5]);
});

function scan(image, state, scale, top) {
  const px = value => Math.round(value * scale);
  const match = (x, y, color) => {
    const pixel = image.getPixel(x, y);
    return colors[color].every((value, i) => Math.abs(pixel[i] - value) <= (color === 'ink' ? 15 : 3));
  };
  const items = chrome[state];
  // 줄 높이와 상자 크기를 CSS px로 정했으므로 글꼴이 달라도 모든 상자가 같은 곳에 있어야 한다.
  for (const index of [...cards, 25]) {
    const [x, y, width, height] = items[index].box;
    const middle = px(x + width - 4);
    const rows = runs(top + px(y) - 3, top + px(y + height) + 3, row => match(middle, row, 'border'));
    near(rows[0][0], top + px(y));
    near(rows.at(-1)[1], top + px(y + height));
    const columns = runs(px(x) - 3, px(x + width) + 3, column => match(column, top + px(y + 1), 'border'));
    assert.equal(columns.length, 1);
    near(columns[0][0], px(x));
    near(columns[0][1], px(x + width));
    if (index !== 25) assert.ok(match(px(x + 5), top + px(y + 4), 'button'), '버튼 배경 ' + index);
  }
  for (const [indices, color] of [[parts, 'part'], [marks, 'mark']]) {
    for (const index of indices) {
      const [x, y, width, height] = items[index].box;
      const column = px(x + width - 2);
      const rows = runs(top + px(y) - 3, top + px(y + height) + 3, row => match(column, row, color));
      assert.equal(rows.length, 1);
      near(rows[0][0], top + px(y));
      near(rows[0][1], top + px(y + height));
    }
  }

  // 글자가 있어야 할 줄에만 잉크가 있고, H의 아래쪽은 모든 줄에서 기준선과 같은 거리에 있다.
  const shifts = [];
  for (const index of cards) {
    const [x, y, width, height] = items[index].box;
    const inner = [px(x + 9), px(x + width - 9)];
    const own = parts.filter(part => {
      const [left, start] = items[part].box;
      return left === x + 10 && start >= y && start < y + Math.max(height, 40);
    });
    const lines = [index, ...own].flatMap(item => items[item].baselines).sort((a, b) => a - b);
    const bottom = Math.max(y + height - 2, lines.at(-1) + 7);
    const used = new Set();
    for (let row = top + px(y + 2); row < top + px(bottom); ++row) {
      let found = false;
      for (let column = inner[0]; column < inner[1] && !found; ++column) found = match(column, row, 'ink');
      if (!found) continue;
      const line = lines.findIndex(value => row >= top + px(value - 17) && row < top + px(value + 7));
      assert.ok(line >= 0, '줄 밖의 글자 ' + index + ':' + row);
      used.add(line);
      if (index !== korean) shifts[index * 4 + line] = row + 1 - (top + lines[line] * scale);
    }
    assert.equal(used.size, lines.length, '글자 누락 ' + index);
  }
  const values = shifts.filter(value => value !== undefined);
  assert.equal(values.length, 15);
  assert.ok(Math.max(...values) - Math.min(...values) <= 1.5, '기준선 간격 ' + values);
  assert.ok(Math.abs(values[0]) <= 4 * scale);
  return items.map(item => item.box[1]);
}

for (const platform of ['chrome', 'android', 'ios']) {
  test(platform + ' · 버튼의 내용은 세로 가운데에, 블록과 Flex 버튼의 내용은 위에 있다', () => {
    const android = platform === 'android';
    for (const state of ['initial', 'changed']) {
      if (platform === 'chrome') {
        const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
        assert.deepEqual([image.width, image.height], [360, 780]);
        scan(image, state, 1, 0);
        continue;
      }
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      scan(image, state, report.scale, report.origin[1]);
    }
  });
}

// 요소 26개에 html, body, main과 Flex 버튼의 글자 항목이 더해진다.
checkMobileRuns({ name, chrome, boxes: 30, texts: 16 });
