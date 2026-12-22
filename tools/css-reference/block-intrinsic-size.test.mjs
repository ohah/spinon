import assert from 'node:assert/strict';
import { test } from 'node:test';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'block-intrinsic-size';
const fixture = 'tests/fixtures/css/c14/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
const cards = [1, 6, 10, 14, 19, 23, 28, 34];
const markers = [4, 8, null, 17, null, 26, 32, 37];
const colors = {
  border: [36, 72, 120], ink: [20, 42, 70], mark: [255, 173, 82], part: [144, 219, 199],
  yellow: [255, 255, 64], green: [0, 255, 64], red: [255, 0, 64], navy: [0, 0, 64],
};

test('내용의 종류와 부모 배치마다 Chrome 기준이 한 번씩 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 39);
  assert.deepEqual(chrome.initial[1], [16, 16, 68, 84]);
  assert.deepEqual(chrome.changed[1], [16, 16, 116, 60]);
  assert.equal(chrome.initial[38][1] - chrome.changed[38][1], 24);

  const samples = JSON.parse(read(reference + '-cases.json'));
  const boxes = new Map(samples.map(sample => [
    [sample.content, sample.tag, sample.layout, sample.width, sample.height, sample.parent].join('/'), sample,
  ]));
  assert.equal(samples.length, 1980);
  assert.equal(boxes.size, samples.length);
  assert.deepEqual(new Set(samples.map(s => s.content)), new Set(Object.keys(chrome.contents)));
  assert.deepEqual(new Set(samples.map(s => s.layout)), new Set(Object.keys(chrome.layouts)));
  const size = key => boxes.get(key).box.slice(2);
  // 최대 너비는 공백까지 포함한 가장 긴 줄, 최소 너비는 가장 긴 단어가 정한다.
  assert.deepEqual(size('blocks/div/block/max-content/fit-content/214'), [116, 60]);
  assert.deepEqual(size('blocks/div/block/min-content/auto/214'), [68, 84]);
  assert.deepEqual(size('blocks/div/block/fit-content/min-content/52'), [68, 84]);
  // 백분율 자식은 상자의 너비를 정한 뒤 그 너비의 절반이 된다.
  const percent = boxes.get('percent/div/block/max-content/fit-content/214');
  assert.equal(percent.boxes[0][2] * 2, percent.box[2] - 20);
  // max-width:100%인 200px 이미지는 최소 너비를 넓히지 않는다.
  assert.deepEqual(size('imageMax/div/block/min-content/auto/214').slice(0, 1), [68]);
  assert.deepEqual(size('imageMax/div/block/max-content/fit-content/214').slice(0, 1), [220]);
  assert.deepEqual(size('blank/div/block/max-content/fit-content/214'), [20, 12]);
});

function scan(image, state, scale, top) {
  const px = value => Math.round(value * scale);
  const match = (x, y, color) => {
    const pixel = image.getPixel(x, y);
    return colors[color].every((value, i) => Math.abs(pixel[i] - value) <= (color === 'ink' ? 15 : 3));
  };
  const across = (y, color) => runs(0, image.width, x => match(x, y, color));
  const rows = runs(top, top + px(690), y => match(px(17), y, 'border'));
  assert.equal(rows.length, 9);
  near(rows[0][0], top + px(16));
  const result = rows.slice(0, 8).map(([y, end], i) => {
    near(rows[i + 1][0] - end, px(12));
    const [left, right] = across(y + px(1), 'border')[0];
    near(left, px(16));
    const inner = [left + px(10), right - px(10)];
    const part = offset => across(y + px(offset), 'part')[0];
    const band = (actual, [start, stop]) => {
      near(actual[0], start);
      near(actual[1], stop);
    };
    let photo = 0;
    if (i === 5) {
      photo = Math.round((inner[1] - inner[0]) * 2 / 3) / scale;
      const [middle, half] = [(inner[0] + inner[1]) / 2, y + px(6) + px(photo) / 2];
      const quadrants = [['yellow', -1, -1], ['green', 1, -1], ['red', -1, 1], ['navy', 1, 1]];
      for (const [color, dx, dy] of quadrants) {
        assert.ok(match(Math.round(middle + dx * px(8)), Math.round(half + dy * px(6)), color), color);
      }
      const rim = runs(y, end, p => match(inner[0] + px(2), p, 'yellow') || match(inner[0] + px(2), p, 'red'));
      near(rim[0][0], y + px(6));
      near(rim.at(-1)[1], y + px(6 + photo));
      const edge = runs(0, image.width, x => match(x, y + px(8), 'yellow') || match(x, y + px(8), 'green'));
      band([edge[0][0], edge.at(-1)[1]], inner);
      band(part(6 + photo + 1), inner);
    } else if (i === 3) {
      band(part(7), [inner[0], (inner[0] + inner[1]) / 2]);
    } else if (i === 6) {
      const [start, stop] = part(7);
      near(start, inner[0]);
      assert.ok(stop + px(4) < inner[1]);
    } else {
      band(part(i === 1 ? 31 : 7), inner);
    }
    const lines = Math.round(((end - y) / scale - 12 - photo) / 24);
    near(end - y, px(12 + photo + 24 * lines));
    for (let line = 0; line < lines; ++line) {
      const from = y + px(6 + photo + 24 * line);
      const ink = runs(from, from + px(24), p => {
        for (let x = inner[0]; x < inner[1]; ++x) if (match(x, p, 'ink')) return true;
        return false;
      });
      assert.ok(ink.reduce((sum, [a, b]) => sum + b - a, 0) >= px(4), '글자 누락 ' + i + ':' + line);
    }
    const marks = across(y + px(1), 'mark');
    assert.equal(marks.length, markers[i] === null ? 0 : 1);
    if (marks.length) {
      near(marks[0][0] - right, px(12));
      near(marks[0][1] - marks[0][0], px(18));
    }
    if (scale === 1) {
      const box = chrome[state][cards[i]];
      [left, y, right - left, end - y].forEach((value, k) => near(value, box[k]));
      if (marks.length) near(marks[0][0], chrome[state][markers[i]][0]);
    }
    return { width: right - left, lines, photo, mark: marks[0]?.[0] };
  });
  const widths = result.map(row => row.width);
  assert.deepEqual(result.map(row => row.lines).toSpliced(2, 1), [state === 'initial' ? 3 : 2, 2, 2, 2, 2, 1, 2]);
  assert.ok([3, 4].includes(result[2].lines));
  near(widths[2], px(96));
  if (state === 'initial') near(widths[0], widths[5]);
  else assert.ok(widths[0] > widths[5]);
  // 세로 Flex의 카드는 부모의 96px보다 넓어도 줄을 나누지 않는다.
  assert.ok(widths[5] < widths[3] && widths[3] < widths[4] && widths[4] > px(96) + 1);
  return { rows, result };
}

for (const platform of ['chrome', 'android', 'ios']) {
  test(platform + ' · 안쪽 블록과 이미지가 카드 너비를 따르고 다음 행이 이동한다', () => {
    const android = platform === 'android';
    const [before, after] = ['initial', 'changed'].map(state => {
      if (platform === 'chrome') {
        const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
        assert.deepEqual([image.width, image.height], [360, 780]);
        return scan(image, state, 1, 0);
      }
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      return scan(image, state, report.scale, report.origin[1]);
    });
    const scale = platform === 'chrome' ? 1 : android ? 2.625 : 3;
    assert.deepEqual(before.result.slice(1), after.result.slice(1));
    near(after.result[0].mark - before.result[0].mark, after.result[0].width - before.result[0].width);
    assert.ok(after.result[0].width > before.result[0].width);
    for (let i = 1; i < 9; ++i) near(before.rows[i][0] - after.rows[i][0], 24 * scale);
  });
}

checkMobileRuns({ name, chrome, boxes: 42, texts: 16, images: 1 });
