import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cell, dashSamples, styleCards, styleCell, styleSheet } from './dash-samples.mjs';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-dashed-borders';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('쿠폰의 테두리를 점으로 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 9);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 점선이 생성기의 결과와 같다', () => {
  const [boxes, styles] = ['dash-pixels', 'dash-style-pixels'].map(file => JSON.parse(read(references + file + '.json')));
  for (const { agent } of [boxes, styles]) assert.match(agent, /Chrome\/159\./);
  assert.deepEqual([boxes.cell, styles.cell, styles.style], [cell, styleCell, styleSheet]);
  assert.deepEqual(boxes.cases.map(({ pixels, ...sample }) => sample), dashSamples());
  assert.deepEqual(styles.cases.map(({ html }) => html), styleCards);
  for (const { cell: size, cases } of [boxes, styles]) {
    for (const { pixels } of cases) assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), size[1]);
  }
});

/** 점선이 있는 띠. `[왼쪽, 위, 오른쪽, 아래, 너비, 모서리의 반지름]`이고 단위는 CSS px이다. 배율 2.625에서는 테두리의 너비를 내림해서 조금씩 위에 있다. */
const bands = {
  android: [[16, 16, 344, 110.1, 3, 20], [18.6, 62.6, 341.4, 63.5, 1, 0], [16, 157.9, 344, 160, 2, 0], [16, 191.8, 344, 193.9, 2, 0],
    [16, 209.9, 344, 269.4, 6, 30], [16, 285.3, 344, 333.2, 2, 0], [16, 349.1, 344, 353, 4, 0]],
  ios: [[16, 16, 344, 111, 3, 20], [19, 63, 341, 64, 1, 0], [16, 159, 344, 161, 2, 0], [16, 193, 344, 195, 2, 0],
    [16, 211, 344, 271, 6, 30], [16, 287, 344, 335, 2, 0], [16, 351, 344, 355, 4, 0]],
};
const texts = [[30, 22, 330, 58], [30, 66, 330, 104]];

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 점선의 자리가 같은 배율의 Chrome과 같다', () => {
    const { scale } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const { compared, different } = differentPixels(loadScreens(proof, platform, state), platform, [0, 0, 360, 352], textAreas(proof, platform, state, texts), 3);
      const onBand = ([x, y]) => bands[platform].some(([left, top, right, bottom, width, radius]) => {
        const [across, down] = [Math.min(x + 1 - left * scale, right * scale - x), Math.min(y + 1 - top * scale, bottom * scale - y)];
        if (across < -1 || down < -1) return false;
        return Math.min(across, down) <= width * scale + 2 || across <= radius * scale + 1 && down <= radius * scale + 1;
      });
      assert.deepEqual(different.filter(pixel => !onBand(pixel)).slice(0, 5), [], platform + ' ' + state);
      // 점과 선분의 자리가 한 픽셀만 어긋나도 색이 통째로 다른 픽셀이 생긴다.
      const offs = different.map(pixel => pixel[2]);
      const [count, largest] = platform === 'ios' ? [11_500, 150] : [11_000, 130];
      assert.ok(offs.length < count && Math.max(...offs) < largest, [platform, state, offs.length, Math.max(...offs)].join(' '));
      assert.ok(compared > 600_000, String(compared));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 12, texts: 3, images: 0, folder: 'c22', platforms: confirmed });
