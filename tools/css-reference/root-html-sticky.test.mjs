import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { cell, scale, step, stickyPages, stickyStyle } from './sticky-samples.mjs';

const name = 'root-html-sticky';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

/** 문서에 놓인 차례대로 적은 요소의 이름. 목록의 갈래에는 `kind`가 있다. */
const elements = [...read(fixture + '.html').toString().split('<body>')[1].matchAll(/<(header|h1|h2|section|article|p|i|ul|li|footer)\b([^>]*)/g)]
  .map(([, tag, attributes]) => ({ tag, kind: attributes.includes('kind') }));
const boxesOf = (state, tag) => chrome[state].flatMap(({ box }, i) => elements[i].tag === tag ? [box] : []);

test('머리글을 낮추면 날짜와 주문이 따라 올라오고 화면 아래의 합계는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual([elements.length, chrome.initial.length, chrome.changed.length], [72, 72, 72]);
  const [before, after] = ['initial', 'changed'].map(state => tag => boxesOf(state, tag));
  assert.deepEqual([before('header')[0][3], after('header')[0][3]], [56, 40]);
  for (const tag of ['h2', 'section', 'article', 'ul', 'li']) {
    assert.deepEqual(after(tag).map(([, y]) => y), before(tag).map(([, y]) => y - 16), tag);
  }
  assert.deepEqual([before('article').at(-1)[3], after('article').at(-1)[3]], [52, 104]);
  // 문서의 아래에 있는 합계가 처음부터 화면의 아래쪽에 붙어 있다.
  assert.deepEqual([before('footer'), after('footer')], Array(2).fill([[0, 731, 360, 49]]));
});

test('비교한 문서가 생성기의 결과와 같다', () => {
  const pages = stickyPages();
  assert.equal(pages.length, 193);
  for (const own of [1, scale]) {
    const reference = JSON.parse(read(references + 'sticky-pages' + (own === 1 ? '' : '-' + own) + '.json'));
    assert.deepEqual([reference.agent, reference.cell, reference.scale, reference.step, reference.style], ['Chrome/159', cell, own, step, stickyStyle]);
    assert.deepEqual(reference.cases.map(({ html }) => html), pages.map(({ html }) => html));
    for (const [i, { scroll, boxes, pixels, hits }] of reference.cases.entries()) {
      // 끝을 넘겨 요청한 자리는 끝에서 멈춘다.
      scroll.forEach((at, axis) => assert.ok(at >= 0 && at <= pages[i].scroll[axis] + 1));
      assert.ok(boxes.length >= pages[i].boxes.length);
      assert.equal(pixels.reduce((sum, [count]) => sum + count, 0), cell[1] * own);
      if (own === 1) assert.equal(hits.length, cell[0] * cell[1] / step ** 2);
    }
    assert.ok(reference.cases.filter(({ scroll, boxes }) => [scroll, ...boxes].flat().some(Boolean)).length > 120);
  }
});

/** 합계는 화면의 높이에 따라 자리가 달라서 그 위까지만 비교한다. */
const visible = [0, 0, 360, 690];
/** 문서가 놓이는 표면의 높이(기기의 픽셀) */
const surface = { android: 2209, ios: 2334 };

/** 글자가 놓인 곳. 글꼴이 플랫폼마다 달라서 비교하지 않는다. 붙은 상자의 자리는 규칙대로 다시 계산한다. */
function texts(state, [page, list]) {
  const [[, , , bar]] = boxesOf(state, 'header');
  const [[, top, , tall]] = boxesOf(state, 'ul');
  let section = null;
  return chrome[state].flatMap(({ box: [x, y, width, height] }, i) => {
    const { tag, kind } = elements[i];
    if (tag === 'section') section = y + height;
    if (tag === 'h1' || (tag === 'i' && !section)) return [[x - 2, y, x + width + 4, y + height]];
    // 날짜는 머리글 아래에 붙고, 구역의 안쪽 여백과 날짜의 바깥 여백만큼 앞에서 멈춘다.
    if (tag === 'h2') {
      const from = Math.max(y, Math.min(page + bar, section - 16 - height)) - page;
      return [[14, from + 6, 200, from + 30]];
    }
    if (tag === 'li') {
      const from = kind ? Math.max(y - list, top) : y - list;
      const rows = [Math.max(top, from + 2), Math.min(top + tall, from + height - 2)];
      return rows[0] < rows[1] ? [[x + 14, rows[0] - page, x + 150, rows[1] - page]] : [];
    }
    return tag === 'p' || tag === 'i' ? [[x - 2, y - page, x + width + 4, y + height - page]] : [];
  });
}

/** 손가락으로 움직이기 전과 뒤의 화면을 같은 자리로 스크롤한 Chrome과 짝짓는다. */
function screensAt(platform, state, at) {
  if (!at) return { scroll: [0, 0], ...loadScreens(proof, platform, state) };
  const path = proof + state + '/' + platform + '-' + at;
  const [report, png] = [JSON.parse(read(path + '.json')), read(path + '.png')];
  assert.equal(report.captureSha256, sha(png));
  const [[left, y], boxes] = [report.pageScrollPx, report.scrollBoxesPx];
  const places = boxes.map(box => box.map(pair => pair.join()).join('/')).join(';');
  assert.ok(report.draw.includes(' page_scroll_px=' + left + ',' + y + ' page_scroll_limit_px=' + report.pageScrollLimitPx + ' scroll_boxes_px=' + places + ' '));
  const [[list, listEnd], ...others] = boxes;
  assert.deepEqual([left, list[0], others], [0, 0, []]);
  const { scale: own, suffix } = platforms[platform];
  const pixels = { page: y, list: list[1], ends: [report.pageScrollLimitPx[1], listEnd[1]] };
  return { pixels, scroll: [y, list[1]].map(px => px / own), device: decodeRgbaPng(png), chrome: decodeRgbaPng(read(proof + 'chrome-' + state + suffix + '-' + at + '.png')) };
}

const confirmed = ['android', 'ios'];
for (const platform of confirmed) {
  test(platform + ' · 손가락으로 움직인 주문 내역을 같은 자리로 스크롤한 Chrome과 똑같이 그린다', () => {
    const { scale: own, origin } = platforms[platform];
    // Android는 문서를 700픽셀, 목록을 500픽셀 끌었고 iOS는 260pt와 180pt 끌었다. 끌기로 인정받을 때까지의 8dp와 10pt는 움직이지
    // 않는다.
    const [onPage, onList] = platform === 'ios' ? [250 * own, 170 * own] : [700, 500].map(px => px - Math.round(8 * own));
    for (const state of ['initial', 'changed']) {
      const [[, , , bar]] = boxesOf(state, 'header');
      for (const at of ['', 'dragged', 'list', 'end']) {
        const screens = screensAt(platform, state, at);
        const label = [platform, state, at, screens.scroll].join(' ');
        const { page, list, ends } = screens.pixels ?? {};
        if (at === 'dragged') assert.deepEqual([page, list], [onPage, 0], label);
        if (at === 'list') assert.deepEqual([page, list], [onPage, onList], label);
        if (at === 'end') assert.deepEqual([page, list], [ends[0], onList], label);
        const { compared, different } = differentPixels(screens, platform, visible, textAreas(proof, platform, at ? state + '-' + at : state, texts(state, screens.scroll)), 3);
        assert.deepEqual(different.filter(([, , difference]) => difference > 8).slice(0, 5), [], label);
        assert.ok(different.length < 100, label + ' ' + different.length);
        assert.ok(compared > 1_200_000, label + ' ' + compared);
        // 머리글은 언제나 화면의 위쪽에 있다. 끝에서는 셋째 날짜가 그 아래에 붙어 있다.
        const colorAt = y => [...screens.device.getPixel(4, origin + Math.round(y))].slice(0, 3);
        assert.deepEqual(colorAt(bar / 2 * own), [0x24, 0x48, 0x78], label);
        if (at === 'end') assert.deepEqual(colorAt((bar + 18) * own), [0xbe, 0xe3, 0xf8], label);
        // 합계는 문서의 끝이 보일 때까지 화면의 아래쪽에 붙어 있다. 위쪽의 선은 1px이다.
        const foot = surface[platform] - (at === 'end' ? 56 + 49 : 49) * own;
        assert.deepEqual([0.5, 20, 48].map(y => colorAt(foot + y * own)), [[0xd5, 0xdd, 0xe5], [255, 255, 255], [255, 255, 255]], label);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 75, texts: 51, firstRevision: 3, changes: 2, folder: 'c12', platforms: confirmed });
