import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, shadowCards, step, styleSheet } from './shadow-samples.mjs';

const name = 'root-html-box-shadow';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('카드의 그림자를 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 12);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 그림자가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read(references + 'shadow-pixels.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, styleSheet]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), shadowCards);
  const count = cell[0] / step * (cell[1] / step);
  for (const { pixels: colors } of pixels.cases) assert.match(colors, new RegExp('^[0-9a-f]{' + 6 * count + '}$'));
});

/** 곡선이 지나는 모서리. `[왼쪽, 위, 오른쪽, 아래, 반지름]`이고 단위는 CSS px이다. */
const curves = [[16, 16, 112, 72, 12], [132, 16, 228, 72, 12], [248, 16, 344, 72, 12], [16, 100, 344, 184, 20], [16, 212, 172, 248, 18],
  [183, 207, 349, 253, 23], [186, 210, 346, 250, 20], [188, 212, 344, 248, 18], [16, 272, 344, 340, 16]];
const texts = [[30, 114, 330, 170]];

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 그림자의 픽셀이 곡선 밖에서 같은 배율의 Chrome과 같다', () => {
    const { scale } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      // Chrome은 둥근 그림자의 자리를 정수 픽셀 쪽으로 옮기고 흐림을 근사해서 최대 4까지 다르다.
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 340], texts, 4);
      const onCurve = ([x, y]) => curves.some(([left, top, right, bottom, radius]) => {
        const across = Math.min(x + 1 - left * scale, right * scale - x);
        const down = Math.min(y + 1 - top * scale, bottom * scale - y);
        return across > -1 && down > -1 && across <= radius * scale + 1 && down <= radius * scale + 1;
      });
      assert.deepEqual(different.filter(pixel => !onCurve(pixel)).slice(0, 5), [], platform + ' ' + state);
      const offs = different.map(pixel => pixel[2]);
      assert.ok(offs.length < 3000 && Math.max(...offs) < 115, [platform, state, offs.length, Math.max(...offs)].join(' '));
      assert.ok(compared > 600_000, String(compared));
      // 카드 아래의 그림자가 바탕보다 어둡다.
      const [shade, plain] = [[180, 187], [355, 330]].map(at => screens.device.getPixel(Math.round(at[0] * scale), platforms[platform].origin + Math.round(at[1] * scale))[0]);
      assert.ok(plain - shade > (state === 'initial' ? 15 : 60), [state, plain, shade].join(' '));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 15, texts: 3, images: 0, folder: 'c22', platforms: confirmed });
