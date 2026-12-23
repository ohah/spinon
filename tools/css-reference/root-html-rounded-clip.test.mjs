import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, clipCards, clipHitSamples, styleSheet } from './rounded-clip-samples.mjs';

const name = 'root-html-rounded-clip';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('카드의 모서리를 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 10);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 상자와 점이 생성기의 결과와 같다', () => {
  const [pixels, hits] = ['rounded-clip-pixels', 'rounded-clip-hits'].map(file => JSON.parse(read(references + file + '.json')));
  for (const { agent } of [pixels, hits]) assert.match(agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.style], [cell, styleSheet]);
  assert.deepEqual(pixels.cases.map(({ html }) => html), clipCards);
  for (const { pixels: rows } of pixels.cases) assert.equal(rows.reduce((sum, [count]) => sum + count, 0), cell[1]);
  assert.deepEqual(hits.cases.map(({ hits: results, ...sample }) => {
    assert.equal(results.length, sample.points.length);
    return sample;
  }), clipHitSamples());
});

/** 배율마다 상자의 자리를 구한다. 테두리의 너비는 기기의 픽셀로 내려간다. */
function layout(scale) {
  const floor = width => Math.floor(width * scale) / scale;
  const card = 16 + 120 + 44 + 2 * floor(2);
  const [photos, bar] = [card + 16, card + 96];
  return {
    bottom: bar + 36,
    /** 곡선이 지나는 모서리. `[왼쪽, 위, 오른쪽, 아래, 반지름]`이고 두 상태에서 큰 반지름을 쓴다. */
    curves: [[16, 16, 344, card, 64], [16, photos, 80, photos + 64, 32], [92, photos, 156, photos + 64, 32], [16, bar, 344, bar + 36, 18]],
    texts: [[32, card - 44, 200, card - 4], [30, bar + 4, 170, bar + 32]],
  };
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 사진과 상자의 픽셀이 곡선 밖에서 같은 배율의 Chrome과 같다', () => {
    const { scale } = platforms[platform];
    const { bottom: end, curves, texts } = layout(scale);
    for (const state of ['initial', 'changed']) {
      const { compared, different } = differentPixels(loadScreens(proof, platform, state), platform, [0, 0, 360, end], texts, 3);
      const onCurve = ([x, y]) => curves.some(([left, top, right, bottom, radius]) => {
        const across = Math.min(x + 1 - left * scale, right * scale - x);
        const down = Math.min(y + 1 - top * scale, bottom * scale - y);
        return across > -1 && down > -1 && across <= radius * scale + 1 && down <= radius * scale + 1;
      });
      assert.deepEqual(different.filter(pixel => !onCurve(pixel)).slice(0, 5), [], platform + ' ' + state);
      const offs = different.map(pixel => pixel[2]);
      assert.ok(offs.length < 3000 && Math.max(...offs) < 115, [platform, state, offs.length, Math.max(...offs)].join(' '));
      assert.ok(compared > 500_000, String(compared));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 13, texts: 3, images: 3, folder: 'c22', platforms: confirmed });
