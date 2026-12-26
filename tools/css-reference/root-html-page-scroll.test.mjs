import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import * as lines from './line-hit-samples.mjs';
import { cell, pageSamples, pageStyle, scale, scrolledPages, scrollStyle, step, viewport } from './page-scroll-samples.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-page-scroll';
const fixture = 'tests/fixtures/css/c13/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

/** 소식마다 상자, 제목, 글의 자리 */
const news = state => Array.from({ length: 10 }, (_, i) => chrome[state].slice(2 + 3 * i, 5 + 3 * i).map(({ box }) => box));

test('소식을 접고 늘리면 뒤의 상자가 옮겨지고 화면에 붙은 상자는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const { initial, changed } = chrome;
  assert.deepEqual([initial.length, changed.length], [34, 34]);
  const fixed = [0, 1, 32, 33];
  assert.deepEqual(fixed.map(i => changed[i]), fixed.map(i => initial[i]));
  const [before, after] = [news('initial'), news('changed')];
  // 첫 소식은 30px 낮아지고 마지막 소식은 66px 높아진다.
  assert.deepEqual([before[0][0][3], after[0][0][3]], [82, 52]);
  assert.deepEqual([before[9][0][3], after[9][0][3]], [82, 148]);
  for (let i = 1; i < 10; ++i) assert.equal(after[i][0][1], before[i][0][1] - 30);
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const load = file => JSON.parse(read(references + file + '.json'));
  const extents = load('page-scroll-extents');
  assert.match(extents.agent, /Chrome\/159\./);
  assert.deepEqual([extents.viewport, extents.style], [viewport, pageStyle]);
  assert.deepEqual(extents.cases.map(({ html, body, content }) => ({ html, body, content })), pageSamples());
  assert.ok(extents.cases.filter(({ extent: [, , x, y] }) => x || y).length > 250);
  const pages = scrolledPages();
  assert.equal(pages.length, 60);
  for (const own of [1, scale]) {
    const reference = load('scrolled-pages' + (own === 1 ? '' : '-' + own));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.step, reference.style], ['Chrome/159', cell, own, step, scrollStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const [i, { scroll, pixels, hits }] of reference.cases.entries()) {
      // 문서의 끝을 넘겨 요청한 자리는 끝에서 멈춘다.
      scroll.forEach((at, axis) => assert.ok(at >= 0 && at <= pages[i].scroll[axis] + 1));
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own === 1) assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
    }
  }
});

test('줄의 빈 곳을 확인한 카드가 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'line-hits.json'));
  assert.deepEqual([reference.agent, reference.cell, reference.step, reference.style], ['Chrome/159', lines.cell, lines.step, lines.cardStyle]);
  assert.deepEqual(reference.cases.map(({ html }) => html), lines.lineCards);
  for (const { hits } of reference.cases) assert.equal(hits.length, lines.cell[0] * lines.cell[1] / lines.step ** 2);
});

/** 화면에 붙은 머리글의 높이 */
const header = 56;
/** 오른쪽 아래의 단추는 화면의 높이에 따라 자리가 달라서 그 위까지만 비교한다. */
const visible = [0, 0, 360, 690];
/** 화면의 글꼴로 배치한 소식의 위와 아래. 모든 글이 한 줄이다. */
const shown = state => Array.from({ length: 10 }, (_, i) => {
  const top = 72 + 98 * i - (state === 'changed' && i ? 30 : 0);
  return [top, top + (state === 'initial' ? 82 : { 0: 52, 9: 148 }[i] ?? 82)];
});
/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. */
const texts = (state, scroll) => [[16, 12, 110, 44], ...shown(state).map(([top]) => [32, top - scroll + 13, 328, top - scroll + 69])];

/** 끌기 전, 끈 뒤, 끝까지 던진 뒤의 화면을 같은 자리로 스크롤한 Chrome과 짝짓는다. */
function screensAt(platform, state, at) {
  if (!at) return { scroll: 0, ...loadScreens(proof, platform, state) };
  const path = proof + state + '/' + platform + '-' + at;
  const [report, png] = [JSON.parse(read(path + '.json')), read(path + '.png')];
  assert.equal(report.captureSha256, sha(png));
  const [x, y] = report.pageScrollPx;
  assert.match(report.draw, new RegExp(' page_scroll_px=' + x + ',' + y + ' page_scroll_limit_px=' + report.pageScrollLimitPx + ' '));
  assert.equal(x, 0);
  const { scale: own, suffix } = platforms[platform];
  return { scroll: y / own, end: report.pageScrollLimitPx[1], device: decodeRgbaPng(png), chrome: decodeRgbaPng(read(proof + 'chrome-' + state + suffix + '-' + at + '.png')) };
}

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 끌고 던진 문서를 같은 자리로 스크롤한 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      for (const at of ['', 'dragged', 'end']) {
        const screens = screensAt(platform, state, at);
        const label = [platform, state, at, screens.scroll].join(' ');
        // Android는 600픽셀, iOS는 220pt를 끌었다. 끌기로 인정받을 때까지의 8dp와 10pt는 움직이지 않는다.
        if (at === 'dragged') assert.equal(Math.round(screens.scroll * own), platform === 'ios' ? 210 * own : 600 - Math.round(8 * own), label);
        if (at === 'end') assert.equal(Math.round(screens.scroll * own), screens.end, label);
        const { compared, different } = differentPixels(screens, platform, visible, textAreas(proof, platform, at ? state + '-' + at : state, texts(state, screens.scroll)), 3);
        // 둥근 모서리와 흐린 그림자까지 같다.
        assert.deepEqual(different.slice(0, 5), [], label);
        assert.ok(compared > 850_000, label + ' ' + compared);
        // 화면에 붙은 머리글은 스크롤해도 같은 자리에 있다.
        assert.deepEqual([...screens.device.getPixel(4, origin + 4)].slice(0, 3), [0x24, 0x48, 0x78], label);
      }
    }
  });

  test(platform + ' · 스크롤한 화면은 처음 화면의 같은 구간과 픽셀이 같다', () => {
    const { scale: own, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const top = screensAt(platform, state, '').device;
      const under = origin + header * own;
      for (const at of ['dragged', 'end']) {
        const { device, scroll } = screensAt(platform, state, at);
        const moved = Math.round(scroll * own);
        let [compared, different, largest] = [0, 0, 0];
        for (let y = under; y + moved < origin + 690 * own; ++y) {
          for (let x = 0; x < 360 * own; ++x) {
            const [a, b] = [device.getPixel(x, y), top.getPixel(x, y + moved)];
            const difference = Math.max(...[0, 1, 2].map(i => Math.abs(a[i] - b[i])));
            ++compared;
            if (difference) ++different;
            largest = Math.max(largest, difference);
          }
        }
        // 흐린 그림자를 늘려 그린 픽셀은 화면의 자리에 따라 한 단계 다를 수 있다.
        assert.ok(compared > 800_000 && different < 10 && largest <= 1, [state, at, compared, different, largest].join(' '));
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 37, texts: 22, changes: 2, folder: 'c13', platforms: confirmed });
