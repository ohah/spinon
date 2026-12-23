import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cell, cornerSamples, hitSamples, styleCards, styleCell, styleSheet } from './corner-samples.mjs';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-border-radius';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('모서리를 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 10);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 상자와 스타일, 점이 생성기의 결과와 같다', () => {
  const load = file => {
    const reference = JSON.parse(read(references + file + '.json'));
    assert.match(reference.agent, /Chrome\/159\./);
    return reference;
  };
  const [pixels, styles, hits] = ['corner-pixels', 'corner-style-pixels', 'corner-hits'].map(load);
  assert.deepEqual(pixels.cell, cell);
  assert.deepEqual(pixels.cases.map(({ pixels: rows, ...sample }) => {
    assert.equal(rows.reduce((sum, [count]) => sum + count, 0), cell[1]);
    return sample;
  }), cornerSamples());
  assert.deepEqual([styles.cell, styles.style], [styleCell, styleSheet]);
  assert.deepEqual(styles.cases.map(({ html }) => html), styleCards);
  assert.ok(styles.cases.every(({ pixels: rows }) => rows.length > 1 || rows[0][1][1] === 'ffffff' || rows[0][1].length > 2));
  assert.deepEqual(hits.cases.map(({ hits: results, ...sample }) => {
    assert.equal(results.length, sample.points.length);
    return sample;
  }), hitSamples());
});

/** 배율마다 상자의 자리를 구한다. 테두리의 너비는 기기의 픽셀로 내려간다. */
function layout(scale) {
  const floor = width => Math.floor(width * scale) / scale;
  const circle = 48 + 2 * floor(3);
  const list = 16 + 52 + 2 * floor(2) + 12;
  const [bubble, note, track] = [list + circle + 12, list + circle + 68, list + circle + 136];
  return {
    bottom: track + 22,
    /** 곡선이 지나는 모서리. `[왼쪽, 위, 오른쪽, 아래, 반지름]`이고 두 상태에서 큰 반지름을 쓴다. */
    curves: [[16, 16, 344, list - 12, 40], ...[0, 1, 2].map(i => [16 + (circle - 12) * i, list, 16 + (circle - 12) * i + circle, list + circle, circle / 2]),
      [16, bubble, 268, bubble + 44, 20], [16, track, 344, track + 22, 11], [19, track + 3, 19 + 322 * 0.6, track + 19, 8]],
    texts: [[36, 28, 330, 62], [32, bubble + 6, 220, bubble + 38], [16, note - 2, 220, note + 58]],
  };
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 칠한 픽셀이 곡선 밖에서 같은 배율의 Chrome과 같다', () => {
    const { scale } = platforms[platform];
    const { bottom: end, curves, texts } = layout(scale);
    for (const state of ['initial', 'changed']) {
      const screen = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screen, platform, [0, 0, 360, end], texts, 3);
      const onCurve = ([x, y]) => curves.some(([left, top, right, bottom, radius]) => {
        const across = Math.min(x + 1 - left * scale, right * scale - x);
        const down = Math.min(y + 1 - top * scale, bottom * scale - y);
        return across > -1 && down > -1 && across <= radius * scale + 1 && down <= radius * scale + 1;
      });
      assert.deepEqual(different.filter(pixel => !onCurve(pixel)).slice(0, 5), [], platform + ' ' + state);
      const offs = different.map(pixel => pixel[2]);
      assert.ok(offs.length < 4000 && Math.max(...offs) < 110, [platform, state, offs.length, Math.max(...offs)].join(' '));
      assert.ok(offs.reduce((sum, off) => sum + off, 0) / offs.length < 15);
      assert.ok(compared > 400_000);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 13, texts: 4, folder: 'c22', platforms: confirmed });
