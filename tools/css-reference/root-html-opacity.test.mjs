import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, opacityCards, pages, step, styleSheet } from './opacity-samples.mjs';
import { source } from './rounded-clip-samples.mjs';

const name = 'root-html-opacity';
const fixture = 'tests/fixtures/css/c19/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('카드의 불투명도를 바꿔도 Chrome에서 상자와 글은 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 11);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'opacity.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual([reference.cell, reference.step, reference.style, reference.pages], [cell, step, styleSheet, pages]);
  assert.equal(reference.canvases.length, pages.length);
  assert.deepEqual(reference.cases.map(({ html }) => html), opacityCards(source));
  const hits = reference.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, reference.cases.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
});

/** 글자가 있는 자리. 배지의 너비는 글꼴을 따르므로 배지의 오른쪽까지 넣는다. 단위는 CSS px이다. */
const texts = [[16, 16, 110, 48], [70, 62, 118, 94], [144, 80, 226, 104], [144, 104, 200, 128], [144, 188, 226, 212], [144, 212, 200, 236], [48, 252, 220, 276]];

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 글자와 둥근 모서리를 뺀 모든 픽셀이 카드를 또렷하게 하기 전과 뒤에 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const [state, colors] of [
      ['initial', ['245,248,251', '195,232,225', '221,169,191']],
      ['changed', ['255,255,255', '144,219,199', '201,80,122']],
    ]) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 310], texts, 3);
      // 둥근 모서리의 섞인 픽셀은 앞뒤 색의 차이가 클수록 조금씩 다르다. 불투명한 배지에서도 같다.
      assert.ok(different.length < 200, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 8), [], platform + ' ' + state);
      assert.ok(compared > 600_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3);
      // 카드와 그 안의 그림, 그림 위에 놓인 배지, 다음 카드의 그림을 비추는 알림이다. 배지에는 그림이 비치지 않는다.
      const expected = [...colors, '58,101,136'].map(rgb => rgb.split(',').map(Number));
      [[300, 100], [30, 120], [66, 78], [60, 247]].forEach(([x, y], i) =>
        assert.ok(color(x, y).every((channel, k) => Math.abs(channel - expected[i][k]) <= 1), state + ' ' + [x, y] + ' ' + color(x, y)));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 14, texts: 8, images: 0, folder: 'c19', platforms: confirmed });
