import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { cell, extentStyle, scale, scrollBoxes, scrolledBoxes, scrolledStyle, step, viewport } from './scroll-box-samples.mjs';

const name = 'root-html-scroll-boxes';
const fixture = 'tests/fixtures/css/c13/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('목록을 낮추고 마지막 메뉴를 늘리면 아래의 상자만 올라온다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = [chrome.initial, chrome.changed].map(state => state.map(({ box }) => box));
  assert.deepEqual([before.length, after.length], [33, 33]);
  // 제목 하나, 메뉴와 그 안의 상자 아홉 개 뒤에 목록과 항목 열 개가 온다.
  assert.deepEqual(after.slice(0, 10), before.slice(0, 10));
  assert.deepEqual([before[10][3], after[10][3]], [312, 228]);
  assert.deepEqual(after.slice(11, 20), before.slice(11, 20));
  assert.deepEqual([before[20][3], after[20][3]], [57, 105]);
  after.slice(21).forEach(([, y], i) => assert.equal(y, before[21 + i][1] - 84));
});

test('비교한 상자와 화면이 생성기의 결과와 같다', () => {
  const load = file => JSON.parse(read(references + file + '.json'));
  const boxes = load('scroll-boxes');
  assert.match(boxes.agent, /Chrome\/159\./);
  assert.deepEqual([boxes.viewport, boxes.scale, boxes.style], [viewport, scale, extentStyle]);
  assert.deepEqual(boxes.cases.map(({ html }) => html), scrollBoxes());
  const ends = boxes.cases.flatMap(({ ends }) => ends);
  assert.ok(ends.length > 500 && ends.filter(end => end.some(Boolean)).length > 300);
  // 왼쪽이나 위로 움직이는 상자도 있다.
  assert.ok(ends.filter(([left, top]) => left < 0 || top < 0).length > 20);
  for (const { html, ends, phone } of boxes.cases) {
    assert.deepEqual([ends.length, phone.length], Array(2).fill(html.split('<ul').length - 1), html);
  }
  const pages = scrolledBoxes();
  assert.equal(pages.length, 98);
  for (const own of [1, scale]) {
    const reference = load('scrolled-boxes' + (own === 1 ? '' : '-' + own));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.step, reference.style], ['Chrome/159', cell, own, step, scrolledStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const [i, { boxes, pixels, hits }] of reference.cases.entries()) {
      assert.equal(boxes.length, pages[i].boxes.length);
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own === 1) assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
    }
    assert.ok(reference.cases.flatMap(({ boxes }) => boxes).filter(at => at.some(Boolean)).length > 100);
  }
});

/** 화면의 아래쪽은 기기마다 높이가 달라서 여기까지만 비교한다. */
const visible = [0, 0, 360, 700];
/** 목록의 높이 */
const height = { initial: 312, changed: 228 };

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. 스크롤한 거리의 단위는 CSS px이다. */
function texts(state, [page, across, down]) {
  const top = y => y - page;
  const list = [116, 116 + height[state]];
  const menus = Array.from({ length: 8 }, (_, i) => 16 + 80 * i - across).map(x => [Math.max(0, x + 8), top(68), Math.min(360, x + 64), top(92)]);
  const items = Array.from({ length: 10 }, (_, i) => 116 + 57 * i - down + (state === 'changed' && i === 9 ? 24 : 0));
  // 목록의 창 밖으로 나간 글자는 보이지 않는다.
  const rows = items.map(y => [Math.max(list[0], y + 14), Math.min(list[1], y + 43)]).filter(([from, to]) => from < to);
  const cards = Array.from({ length: 4 }, (_, i) => 116 + height[state] + 16 + 96 * i);
  return [[14, top(16), 200, top(48)], ...menus.filter(([left, , right]) => left < right), ...rows.map(([from, to]) => [30, top(from), 330, top(to)]), ...cards.map(y => [30, top(y + 12), 330, top(y + 68)])]
    .filter(([, from, , to]) => to > 0 && from < 780).map(([left, from, right, to]) => [left, Math.max(0, from), right, to]);
}

/** 손가락으로 움직이기 전과 뒤의 화면을 같은 자리로 스크롤한 Chrome과 짝짓는다. */
function screensAt(platform, state, at) {
  if (!at) return { scroll: [0, 0, 0], ...loadScreens(proof, platform, state) };
  const path = proof + state + '/' + platform + '-' + at;
  const [report, png] = [JSON.parse(read(path + '.json')), read(path + '.png')];
  assert.equal(report.captureSha256, sha(png));
  const [[left, y], boxes] = [report.pageScrollPx, report.scrollBoxesPx];
  const places = boxes.map(box => box.map(pair => pair.join()).join('/')).join(';');
  assert.ok(report.draw.includes(' page_scroll_px=' + left + ',' + y + ' page_scroll_limit_px=' + report.pageScrollLimitPx + ' scroll_boxes_px=' + places + ' '));
  const [[menu, menuEnd], [list, listEnd]] = boxes;
  assert.deepEqual([left, menu[1], list[0]], [0, 0, 0]);
  const { scale: own, suffix } = platforms[platform];
  const pixels = { page: y, menu: menu[0], list: list[1], ends: [report.pageScrollLimitPx[1], menuEnd[0], listEnd[1]] };
  return { pixels, scroll: [y, menu[0], list[1]].map(px => px / own), device: decodeRgbaPng(png), chrome: decodeRgbaPng(read(proof + 'chrome-' + state + suffix + '-' + at + '.png')) };
}

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 손가락으로 움직인 메뉴와 목록을 같은 자리로 스크롤한 Chrome과 똑같이 그린다', () => {
    const { scale: own } = platforms[platform];
    // Android는 400픽셀, iOS는 150pt를 끌었다. 끌기로 인정받을 때까지의 8dp와 10pt는 움직이지 않는다.
    const dragged = platform === 'ios' ? 140 * own : 400 - Math.round(8 * own);
    for (const state of ['initial', 'changed']) {
      for (const at of ['', 'across', 'dragged', 'end']) {
        const screens = screensAt(platform, state, at);
        const label = [platform, state, at, screens.scroll].join(' ');
        const { page, menu, list, ends } = screens.pixels ?? {};
        if (at === 'across') assert.deepEqual([page, menu, list], [0, dragged, 0], label);
        if (at === 'dragged') assert.deepEqual([page, menu, list], [0, dragged, dragged], label);
        // 목록이 끝에 닿은 뒤에 새로 던지면 문서가 움직인다. 바꾼 뒤의 문서는 Android의 화면보다 짧다.
        if (at === 'end') assert.deepEqual([page, menu, list], [ends[0], dragged, ends[2]], label);
        if (at === 'end') assert.equal(ends[0] > 0, state === 'initial' || platform === 'ios', label);
        const { compared, different } = differentPixels(screens, platform, visible, textAreas(proof, platform, at ? state + '-' + at : state, texts(state, screens.scroll)), 3);
        // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다. 모서리에서 잘린 항목은 배경과 두 번 섞인다.
        assert.ok(different.length < (platform === 'ios' ? 600 : 400), label + ' ' + different.length);
        assert.deepEqual(different.filter(([, , difference]) => difference > 20), [], label);
        assert.ok(compared > 950_000, label + ' ' + compared);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 56, texts: 38, changes: 2, folder: 'c13', platforms: confirmed });
