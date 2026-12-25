import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { cardStyle, cell, gradientCards, gradientInlines, gradientPages, gradientUses, pageCell, scale } from './gradient-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-gradients';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('사용량과 페이지의 색을 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 8);
  assert.deepEqual(chrome.changed, chrome.initial);
});

test('비교한 카드와 문서가 생성기의 결과와 같고, 정한 간격의 픽셀이 모두 있다', () => {
  const [shapes, places] = gradientCards();
  const cards = [['gradient-shapes', shapes, 60], ['gradient-places', places, 60], ['gradient-inlines', gradientInlines(), 60], ['gradient-uses', gradientUses, 65], ['gradient-pages', gradientPages(), 40]];
  assert.deepEqual(cards.map(([, all]) => all.length), [240, 240, 120, 65, 85]);
  for (const [file, all, small] of cards) {
    const isPage = file === 'gradient-pages';
    const size = isPage ? pageCell : cell;
    for (const [at, step, expected] of [[1, 3, all], [scale, 5, all.slice(0, small)]]) {
      const reference = JSON.parse(read(references + file + (at === 1 ? '' : '-' + at) + '.json'));
      assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.step, reference.style], ['Chrome/159', size, at, step, cardStyle]);
      // 문서에는 요청한 자리가 아니라 실제로 스크롤한 자리를 적는다.
      const inputs = reference.cases.map(({ pixels, scroll, ...input }) => isPage ? input : input.html);
      assert.deepEqual(inputs, isPage ? expected.map(({ scroll, ...page }) => page) : expected);
      const [width, height] = size.map(side => side * at);
      for (const { pixels } of reference.cases) {
        assert.equal(pixels.length, Math.ceil(height / step));
        pixels.forEach((row, i) => {
          const count = row.reduce((sum, value, at) => at % 2 ? sum : sum + value, 0);
          assert.equal(count, Math.ceil((width - i % step) / step));
        });
      }
    }
  }
});

/** 글자가 놓인 곳. 단위는 CSS px이다. */
const texts = [[16, 16, 134, 46], [32, 72, 96, 102], [246, 72, 330, 102], [16, 158, 290, 216], [16, 316, 150, 348]];
/** 둥근 상자와 원의 바깥 끝, 원 안에서 색이 바뀌는 곳. 곡선에서 섞인 픽셀은 조금 다를 수 있다. */
const curves = [[14, 58, 346, 114], [14, 126, 346, 144], [14, 228, 90, 304]];
/** 막대와 원 그래프에서 상태마다 색이 다른 자리 */
const samples = [[200, 135], [26, 280]];

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 카드와 막대, 원 그래프, 두 줄에 걸친 글, 페이지의 배경을 Chrome과 같은 색으로 칠한다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      // Chrome은 그러데이션에 한 단계의 점묘를 섞는다.
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 362], texts, 2);
      const isOnCurve = ([x, y]) => curves.some(([left, top, right, bottom]) => x >= left * own && x <= right * own && y >= top * own && y <= bottom * own);
      assert.deepEqual(different.filter(pixel => !isOnCurve(pixel)).slice(0, 5), [], platform + ' ' + state);
      const offs = different.map(pixel => pixel[2]);
      assert.ok(offs.length < 500 && Math.max(0, ...offs) < 12, [platform, state, offs.length, Math.max(0, ...offs)].join(' '));
      assert.ok(compared > 700_000, String(compared));
      const isRose = samples.map(([x, y]) => {
        const [red, green] = screens.device.getPixel(Math.round(x * own), origin + Math.round(y * own));
        return red > 180 && green < 110;
      });
      assert.deepEqual(isRose, [state === 'changed', state === 'changed'], platform + ' ' + state);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 12, texts: 5, changes: 3, folder: 'c22', platforms: confirmed });
