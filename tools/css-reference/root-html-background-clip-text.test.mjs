import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cell, clipTextPages, clipTextStyle, scale, scrolledPages, step } from './clip-text-samples.mjs';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-background-clip-text';
const fixture = 'tests/fixtures/css/c22/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('색만 바꾸고 상자는 움직이지 않는다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual([chrome.initial.length, chrome.changed.length], [9, 9]);
  assert.deepEqual(chrome.changed, chrome.initial);
  // 제목은 두 줄이다.
  assert.equal(chrome.initial[0].texts.length + chrome.initial[0].inlines[0].length, 2);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  for (const [file, pages, count] of [['clip-text-pages', clipTextPages(), 230], ['clip-text-scrolled', scrolledPages(), 20]]) {
    assert.equal(pages.length, count);
    for (const own of [1, scale]) {
      const reference = JSON.parse(read(references + file + (own === 1 ? '' : '-' + own) + '.json'));
      assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.style], ['Chrome/159', cell, own, clipTextStyle]);
      assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
      for (const [i, { pixels, hits, scroll, boxes }] of reference.cases.entries()) {
        assert.equal(pixels.reduce((sum, [rows]) => sum + rows, 0), cell[1] * own);
        if (own === 1) assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
        if (!scroll) continue;
        const [asked, reached] = [pages[i], { scroll, boxes }].map(at => [...at.scroll, ...at.boxes.flat()]);
        assert.ok(asked.length === reached.length && asked.every((px, axis) => Math.abs(px - reached[axis]) < 0.5), String(i));
      }
    }
  }
});

/** 글자의 안쪽처럼 둘레의 색이 거의 같은 픽셀에서 배경과 다른 색을 칠한 것 */
function solidPixels({ chrome: screen, device }, platform, [left, top, right, bottom], background) {
  const { scale: own, origin } = platforms[platform];
  const [x0, y0, x1, y1] = [left, top, right, bottom].map(value => Math.round(value * own));
  const color = (image, x, y) => [...image.getPixel(x, y)].slice(0, 3);
  const off = (a, b) => Math.max(...a.map((value, i) => Math.abs(value - b[i])));
  let count = 0, largest = 0;
  const found = new Set();
  for (let y = y0; y < y1; ++y) {
    for (let x = x0; x < x1; ++x) {
      const own = color(screen, x, y);
      if (off(own, background) < 40) continue;
      const around = [[-1, -1], [1, -1], [-1, 1], [1, 1], [0, -1], [0, 1], [-1, 0], [1, 0]];
      if (around.some(([a, b]) => off(own, color(screen, x + a, y + b)) > 6)) continue;
      ++count;
      largest = Math.max(largest, off(own, color(device, x, origin + y)));
      found.add(own.map(value => value >> 4).join());
    }
  }
  return { count, largest, colors: found.size };
}

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 글자로 오려 낸 배경을 Chrome과 똑같이 그린다', () => {
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      // 제목과 할인율, 남은 수량의 글자 안쪽은 그러데이션의 색까지 같다.
      for (const [area, background, least] of [[[20, 20, 340, 112], [237, 242, 247], 9_000], [[32, 246, 200, 286], [255, 255, 255], 4_000]]) {
        const { count, largest, colors } = solidPixels(screens, platform, area, background);
        assert.ok(count > least, label + ' ' + count);
        assert.ok(largest <= 2, label + ' ' + largest);
        assert.ok(colors >= 4, label + ' ' + colors);
      }
      // 글자가 없는 곳
      const hidden = [[18, 18, 342, 116], [30, 130, 150, 214], [30, 244, 330, 396], [90, 412, 270, 456]];
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 460], hidden, 3);
      assert.deepEqual(different.filter(([, , difference]) => difference > 10).slice(0, 5), [], label);
      assert.ok(different.length < 200, label + ' ' + different.length);
      assert.ok(compared > 480_000, label + ' ' + compared);
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 12, texts: [11, 11], firstRevision: 2, changes: 5, folder: 'c22', platforms: confirmed });
