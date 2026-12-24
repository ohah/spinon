import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { cell, logicalCards, scales, styleSheet } from './logical-property-samples.mjs';

const name = 'root-html-logical-properties';
const fixture = 'tests/fixtures/css/c07/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('글의 방향을 바꾸면 Chrome에서 상자가 부모의 안쪽에서 좌우로 뒤집힌다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 7);
  const [section] = [chrome.initial[1].box];
  for (const index of [2, 4, 6]) {
    const [before, after] = [chrome.initial[index].box, chrome.changed[index].box];
    assert.deepEqual([after[1], after[2], after[3]], [before[1], before[2], before[3]]);
    // 부모의 왼쪽 끝까지의 거리가 오른쪽 끝까지의 거리로 바뀐다.
    const left = before[0] - section[0];
    const right = section[0] + section[2] - after[0] - after[2];
    assert.ok(Math.abs(left - right) < 0.01, [index, left, right].join(' '));
  }
});

test('비교한 상자가 생성기의 결과와 같다', () => {
  for (const scale of scales) {
    const reference = JSON.parse(read(references + 'logical-properties-' + scale + '.json'));
    assert.match(reference.agent, /Chrome\/159\./);
    assert.deepEqual([reference.scale, reference.cell, reference.style], [scale, cell, styleSheet]);
    assert.deepEqual(reference.cases.map(({ html }) => html), logicalCards());
  }
});

/** 글자가 있는 자리. 단위는 CSS px이다. */
const texts = {
  initial: [[16, 16, 344, 48], [46, 80, 162, 104], [104, 130, 200, 154], [56, 174, 122, 198], [16, 219, 200, 246]],
  changed: [[16, 16, 344, 48], [198, 80, 314, 104], [160, 130, 256, 154], [238, 174, 304, 198], [16, 219, 200, 246]],
};

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 글자를 뺀 모든 픽셀이 두 방향에서 같은 배율의 Chrome과 같다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 250], texts[state], 3);
      assert.deepEqual(different.slice(0, 5), [], platform + ' ' + state);
      assert.ok(compared > 400_000, String(compared));
      const color = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3).join();
      // 두 말풍선의 테두리는 글이 시작하는 쪽과 끝나는 쪽에 있다.
      const edges = state === 'initial' ? [[30, 90], [317, 140]] : [[330, 90], [43, 140]];
      assert.deepEqual(edges.map(at => color(...at)), ['36,72,120', '201,80,122'], state);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 10, texts: 5, images: 0, folder: 'c07', platforms: confirmed });
