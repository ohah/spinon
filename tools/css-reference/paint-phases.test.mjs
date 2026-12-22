import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'paint-phases';
const fixture = 'tests/fixtures/css/c14/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
const ink = '#142a46';
// 글자 가장자리의 혼합색을 뺀 배경, 테두리, 상자와 이미지의 색이다.
const solid = ['#edf2f7', '#244878', '#a7d6ff', '#ffad52', '#90dbc7', '#c9507a'];
const rgb = color => [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16));

// 저장한 [줄 수, 값, 너비, …]를 줄마다 360칸으로 푼다.
const expand = rows => rows.flatMap(([count, ...runs]) => {
  const line = [];
  for (let i = 0; i < runs.length; i += 2) line.push(...Array(runs[i + 1]).fill(runs[i]));
  assert.equal(line.length, 360);
  return Array(count).fill(line);
});
const pixels = Object.fromEntries(['initial', 'changed'].map(state => [
  state, expand(chrome[state].pixels).map(line => line.map(index => chrome.colors[index])),
]));
// 행과 칸의 왼쪽 위다. 칸은 90×60px이고 첫 행의 위쪽 여백은 6px이다.
const tile = (row, column) => [column * 90, 6 + row * 60];

test('원본 문서와 상태를 Chrome 기준이 모두 다루고 첫 상자를 바꾸면 위아래가 바뀐다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  for (const state of ['initial', 'changed']) {
    assert.equal(pixels[state].length, 6 + 60 * 8);
    assert.equal(expand(chrome[state].hits).length, pixels[state].length);
  }
  // 첫 상자의 자식은 블록일 때 다음 상자에 가려지고, Flex 항목일 때 그 위에 보인다.
  const [x, y] = tile(0, 0);
  const at = state => pixels[state][y + 8 + 18][x + 10 + 15];
  assert.deepEqual([at('initial'), at('changed')], ['#ffad52', '#90dbc7']);
  const different = pixels.initial.flatMap((line, row) =>
    line.flatMap((color, column) => color === pixels.changed[row][column] ? [] : [[column, row]]));
  assert.equal(different.length, 30 * 10);
});

function compare(image, state, scale, top) {
  const px = value => Math.round(value * scale);
  const match = (x, y, color, limit) => {
    const pixel = image.getPixel(x, y);
    return rgb(color).every((value, i) => Math.abs(pixel[i] - value) <= limit);
  };
  const expected = pixels[state];
  let compared = 0;
  // 색이 바뀌는 곳에서 2px 넘게 떨어진 지점을 비교한다. 실제 H는 Ahem의 네모 안에 들어간다.
  for (let y = 2; y < expected.length - 2; ++y) {
    for (let x = 2; x < 358; ++x) {
      const color = expected[y][x];
      if (!solid.includes(color)) continue;
      const near = [-2, 0, 2].flatMap(dy => [-2, 0, 2].map(dx => expected[y + dy][x + dx]));
      if (near.some(other => other !== color)) continue;
      assert.ok(match(px(x + 0.5), top + px(y + 0.5), color, 3), [state, x, y, color].join(' '));
      ++compared;
    }
  }
  // 높이가 14px인 상자에서 넘친 글자는 다음 상자의 배경 위에 보인다.
  for (const [row, column] of [[0, 1], [2, 0], [2, 2], [5, 2]]) {
    const [x, y] = tile(row, column);
    let letters = 0;
    for (let v = top + px(y + 8 + 14); v < top + px(y + 8 + 20); ++v) {
      for (let u = px(x + 10); u < px(x + 66); ++u) if (match(u, v, ink, 15)) ++letters;
    }
    assert.ok(letters >= 2 * scale * scale, '가려진 글자 ' + [row, column, letters]);
  }
  return compared;
}

for (const platform of ['android', 'ios']) {
  test(platform + ' · 넘친 글자, 이미지와 항목이 Chrome과 같은 순서로 보인다', () => {
    const android = platform === 'android';
    for (const state of ['initial', 'changed']) {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      assert.ok(compare(image, state, report.scale, report.origin[1]) > 100_000);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 145, texts: 30, images: 4, firstRevision: 4 });
