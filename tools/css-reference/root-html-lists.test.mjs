import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, listCards, markerLists, styleSheet } from './list-samples.mjs';

const name = 'root-html-lists';
const fixture = 'tests/fixtures/css/c25/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('번호를 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 19);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 목록이 생성기의 결과와 같다', () => {
  const [texts, pixels] = ['list-markers', 'list-pixels'].map(file => JSON.parse(read(references + file + '.json')));
  for (const { agent } of [texts, pixels]) assert.match(agent, /Chrome\/159\./);
  assert.deepEqual(texts.cases.map(({ html }) => html), markerLists());
  assert.equal(texts.cases.flatMap(({ markers }) => markers).length, 775);
  assert.deepEqual([pixels.cell, pixels.style], [cell, styleSheet]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), listCards);
});

/** 점이 있는 항목의 왼쪽 끝과 첫 줄의 위 끝. 단위는 CSS px이다. */
const items = [[56, 36], [56, 64], [96, 92], [96, 120], [136, 148]];

/** 영역에서 진한 픽셀이 차지하는 `[왼쪽, 위, 오른쪽, 아래]` */
function inkBox(image, top, [left, from, right, to]) {
  const box = [Infinity, Infinity, -1, -1];
  for (let y = from; y < to; ++y) {
    for (let x = left; x < right; ++x) {
      if (image.getPixel(x, top + y)[1] > 165) continue;
      box[0] = Math.min(box[0], x);
      box[1] = Math.min(box[1], y);
      box[2] = Math.max(box[2], x + 1);
      box[3] = Math.max(box[3], y + 1);
    }
  }
  return box;
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 점의 크기와 자리, 글과의 간격이 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    const px = value => Math.round(value * scale);
    for (const state of ['initial', 'changed']) {
      const { device, chrome: screen } = loadScreens(proof, platform, state);
      for (const [x, y] of items) {
        const rows = [px(y) - 4, px(y + 28) + 4];
        const boxes = [[device, origin], [screen, 0]].map(([image, top]) =>
          [[px(x - 32), rows[0], px(x) - 3, rows[1]], [px(x), rows[0], px(x + 60), rows[1]]].map(area => inkBox(image, top, area)));
        const [[mark, text], [expected, expectedText]] = boxes;
        const label = [platform, state, x, y].join(' ');
        assert.deepEqual([mark[0], mark[2], mark[3] - mark[1]], [expected[0], expected[2], expected[3] - expected[1]], label);
        // 글의 기준선이 기기에서 2픽셀까지 다르다. 점은 같은 줄의 글과 함께 움직인다.
        assert.equal(mark[1] - text[1], expected[1] - expectedText[1], label);
        assert.ok(Math.abs(mark[1] - expected[1]) <= 2, label);
      }
    }
  });

  test(platform + ' · 번호만 바뀌고 나머지 화면은 그대로다', () => {
    const [initial, changed] = ['initial', 'changed'].map(state => loadScreens(proof, platform, state).device);
    const { scale, origin } = platforms[platform];
    const rows = new Set();
    for (let y = 0; y < Math.round(396 * scale); ++y) {
      for (let x = 0; x < Math.round(360 * scale); ++x) {
        const [a, b] = [initial, changed].map(screen => screen.getPixel(x, origin + y));
        if ([0, 1, 2].every(i => a[i] === b[i])) continue;
        assert.ok(x < 56 * scale, [x / scale, y / scale].join(','));
        rows.add(Math.floor((y / scale - 192) / 28));
      }
    }
    // 두 번째 목록의 첫 줄, 셋째 줄, 넷째 줄
    assert.deepEqual([...rows].sort(), [0, 2, 3]);
  });
}

checkMobileRuns({ name, chrome, boxes: 24, texts: 21, images: 0, folder: 'c25', platforms: confirmed });
