import assert from 'node:assert/strict';
import { test } from 'node:test';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'overflow-box-size';
const fixture = 'tests/fixtures/css/c14/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
const colors = {
  border: [36, 72, 120], ink: [20, 42, 70], mark: [255, 173, 82],
  card: [167, 214, 255], part: [144, 219, 199],
};
// 기준 좌표에서 카드의 번호다. 보이는 카드의 글자는 상자 밖으로 넘치고, 숨기는 카드에서는 잘린다.
const cards = [1, 4, 5, 8, 9, 11, 14, 15, 17, 21];
const visible = [4, 5, 8, 9];
const marks = [2, 6, 12, 19, 22];

test('넘침 처리, 내용, 크기, 부모 배치마다 Chrome 기준이 한 번씩 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 24);
  // 숨기는 카드는 세로 Flex에 맞춰 줄어들고 아래 표식이 올라온다.
  assert.deepEqual([1, 2].map(i => chrome.initial[i].box), [[16, 16, 120, 36], [16, 52, 30, 24]]);
  assert.deepEqual([1, 2].map(i => chrome.changed[i].box), [[16, 16, 120, 24], [16, 40, 30, 24]]);
  assert.deepEqual(chrome.changed.slice(3), chrome.initial.slice(3));

  const samples = JSON.parse(read(reference + '-cases.json'));
  const values = new Map(samples.map(sample => [
    [sample.tag, sample.overflow, sample.content, sample.size, sample.layout].join('/'), sample,
  ]));
  assert.equal(samples.length, 2832);
  assert.equal(values.size, samples.length);
  for (const [key, table] of [['content', 'contents'], ['size', 'sizes'], ['layout', 'layouts']]) {
    assert.deepEqual(new Set(samples.map(s => s[key])), new Set(Object.keys(chrome[table])));
  }
  const box = key => values.get(key).box;
  // 가로 Flex에서 보이는 카드는 긴 단어보다 좁아지지 않고, 숨기는 카드는 남은 너비까지 줄어든다.
  assert.deepEqual(box('div/visible/word/auto/row'), [0, 0, 84, 36]);
  assert.deepEqual(box('div/hidden/word/auto/row'), [0, 0, 60, 36]);
  // 바깥 너비가 내용으로 정해질 때 flex-basis는 숨기는 카드의 너비를 제한할 뿐 늘리지 않는다.
  assert.deepEqual(box('div/hidden/empty/basisWide/innerRow'), [0, 0, 20, 30]);
  assert.deepEqual(box('div/hidden/word/basis/innerRow'), [0, 0, 30, 36]);
  // 글자의 기준선이 숨기는 카드보다 아래에 있으면 카드의 아래쪽을 기준선으로 쓴다.
  assert.notDeepEqual(box('div/hidden/text/short/baseline'), box('div/visible/text/short/baseline'));
});

function scan(image, state, scale, top) {
  const px = value => Math.round(value * scale);
  const match = (x, y, color) => {
    const pixel = image.getPixel(x, y);
    return colors[color].every((value, i) => Math.abs(pixel[i] - value) <= (color === 'ink' ? 15 : 3));
  };
  const items = chrome[state];
  // 카드 14의 아래쪽은 카드 15의 글자 기준선에 맞춰지므로 글꼴에 따라 위치가 달라진다.
  // Ahem의 H는 기준선보다 3px 아래까지 채우고, 시스템 글꼴의 H는 기준선에서 끝난다.
  const [x15, y15, , height15] = items[15].box;
  let letters = 0;
  for (let row = top + px(y15 + 3); row < top + px(y15 + height15 - 3); ++row) {
    for (let column = px(x15 + 10); column < px(x15 + 40); ++column) if (match(column, row, 'ink')) letters = row + 1;
  }
  const baseline = (letters - top) / scale - (scale === 1 ? 3 : 0);
  const bottom14 = items[14].box[1] + items[14].box[3];
  assert.ok(Math.abs(baseline - bottom14) <= 1.5, '기준선 ' + baseline);
  const positioned = items.map(({ box: [x, y, ...size] }, i) => [x, i === 14 ? baseline - size[1] : y, ...size]);
  for (const index of [...cards, 23]) {
    const [x, y, width, height] = positioned[index];
    const middle = px(x + width - 1);
    const rows = runs(top + px(y) - 3, top + px(y + height) + 3, row => match(middle, row, 'border'));
    assert.equal(rows.length, 1);
    near(rows[0][0], top + px(y));
    near(rows[0][1], top + px(y + height));
    const columns = runs(px(x) - 3, px(x + width) + 3, column => match(column, top + px(y + 1), 'border'));
    assert.equal(columns.length, 1);
    near(columns[0][0], px(x));
    near(columns[0][1], px(x + width));
    if (index !== 23) assert.ok(match(px(x + 5), top + px(y + 4), 'card'), '카드 배경 ' + index);
  }
  for (const index of marks) {
    const [x, y, width, height] = items[index].box;
    const rows = runs(top + px(y) - 3, top + px(y + height) + 3, row => match(px(x + width - 2), row, 'mark'));
    assert.equal(rows.length, 1);
    near(rows[0][0], top + px(y));
    near(rows[0][1], top + px(y + height));
  }

  // 글자가 있는 물리 픽셀의 줄과 칸을 카드 밖 8px까지 찾는다.
  const ink = index => {
    const [x, y, width, height] = positioned[index];
    const found = [];
    for (let row = top + px(y - 4); row < top + px(y + height + 8); ++row) {
      for (let column = px(x + 3); column < px(x + width + 8); ++column) {
        if (match(column, row, 'ink')) found.push([column, row]);
      }
    }
    return found;
  };
  const shifts = [];
  for (const index of cards) {
    const [x, y, width, height] = items[index].box;
    const hidden = !visible.includes(index) && index !== 15 && (index !== 1 || state === 'changed');
    const pixels = ink(index);
    if (index === 14 || index === 17) {
      // 줄이 카드보다 아래에 있거나 글자가 없는 카드다.
      assert.equal(pixels.length, 0, '남은 글자 ' + index);
      continue;
    }
    assert.ok(pixels.length > 0, '글자 누락 ' + index);
    const bottom = Math.max(...pixels.map(([, row]) => row)) + 1;
    const right = Math.max(...pixels.map(([column]) => column)) + 1;
    if (hidden) {
      assert.ok(bottom <= top + px(y + height - 2) + 1, '아래로 넘친 글자 ' + index);
      assert.ok(right <= px(x + width - 2) + 1, '오른쪽으로 넘친 글자 ' + index);
    } else {
      shifts.push(bottom - (top + items[index].baselines[0] * scale));
    }
    if (visible.includes(index)) assert.ok(bottom > top + px(y + height), '잘린 글자 ' + index);
    // 한 줄로 이어진 긴 글자는 안쪽 여백의 끝까지 보이고 거기서 끊긴다.
    if (index === 11) assert.ok(right > px(x + width - 14), '일찍 잘린 글자');
  }
  assert.equal(shifts.length, state === 'initial' ? 6 : 5);
  assert.ok(Math.max(...shifts) - Math.min(...shifts) <= 1.5, '기준선 간격 ' + shifts);
  assert.ok(Math.abs(shifts[0]) <= 4 * scale);

  // 높이가 40px인 안쪽 블록은 숨기는 카드의 안쪽 여백 경계까지만 보인다.
  const [x, y, width, height] = items[17].box;
  const rows = runs(top + px(y), top + px(y + height + 24), row => match(px(x + width - 14), row, 'part'));
  assert.equal(rows.length, 1);
  near(rows[0][0], top + px(items[18].box[1]));
  near(rows[0][1], top + px(y + height - 2));
}

for (const platform of ['chrome', 'android', 'ios']) {
  test(platform + ' · 보이는 카드의 글자는 넘치고 숨기는 카드의 내용은 안쪽에서 잘린다', () => {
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

test('모든 픽셀과 입력 대상의 Chrome 기준이 원본 문서와 화면 전체를 다룬다', () => {
  const clip = JSON.parse(read('tests/fixtures/css/references/overflow-clip.json'));
  assert.equal(sha(read('tests/fixtures/css/c14/overflow-clip.html')), clip.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), clip.fontSha256);
  assert.match(clip.agent, /Chrome\/159\./);
  assert.deepEqual(Object.keys(clip.states), ['normal', 'body', 'both']);
  const total = rows => rows.reduce((sum, [count, ...runs]) => {
    assert.equal(runs.filter((_, i) => i % 2).reduce((a, b) => a + b, 0), 360);
    return sum + count;
  }, 0);
  for (const state of Object.keys(clip.states)) {
    // 여섯 행은 76px, 가운데 막대는 4px, 첫 행의 위쪽 여백은 6px이다.
    assert.equal(total(clip[state].pixels), 6 + 76 * 6 + 4);
    assert.equal(total(clip[state].hits), 6 + 76 * 3);
  }
  // body에만 지정한 hidden은 화면에 적용되어 아무것도 자르지 않는다. 둘 다 지정하면 body가 자른다.
  assert.deepEqual(clip.body.pixels, clip.normal.pixels);
  assert.deepEqual(clip.body.hits, clip.normal.hits);
  assert.deepEqual([clip.normal.body[1], clip.body.body, clip.both.body], [6, [0, 6, 360, 100], [0, 0, 360, 100]]);
  assert.notDeepEqual(clip.both.pixels, clip.normal.pixels);
});

// 요소 24개에 html, body, main과 Flex 버튼의 글자 항목이 더해진다.
checkMobileRuns({ name, chrome, boxes: 28, texts: 10 });
