import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms, textAreas } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { scrolledStyle } from './transform-samples.mjs';
import { cell, phonePages, scale, scrolledTurnedPages, turnedPages, turnedStyle } from './turned-samples.mjs';

const name = 'root-html-turned';
const fixture = 'tests/fixtures/css/c23/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const reference = file => JSON.parse(read('tests/fixtures/css/references/' + file + '.json'));
const chrome = reference(name);

test('답을 바꾸면 화살표와 재생 표시가 돌고 오른쪽 그림의 해가 반대편으로 옮겨 간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  const [before, after] = ['initial', 'changed'].map(state => chrome[state].map(item => item.box));
  assert.deepEqual([before.length, after.length], [33, 33]);
  // 답이 바뀌어도 그림과 줄무늬, 이름표가 놓인 자리는 같다.
  for (const i of [0, 1, 4, 5, 12, 14, 15, 16, 17, 19, 22, 29, 30, 31, 32]) assert.deepEqual(before[i], after[i]);
  assert.equal(before[3][3] - after[3][3], 24);
  assert.equal(after[7][3] - before[8][3], 24);
  assert.equal(before[6][1] - after[6][1], 5);
  assert.equal(after[13][0] - before[13][0], 128);
  assert.deepEqual(before[18].slice(2), after[18].slice(2).reverse());
  assert.deepEqual([before[20], after[20]], [[300, 290, 26, 26], [204, 322, 26, 26]]);
  assert.deepEqual(before[30], [16, 408, 28, 72]);
});

test('배율마다 생성한 문서, 스크롤한 자리와 Chrome의 픽셀 및 입력 표본 수가 일치한다', () => {
  for (const at of [1, scale]) {
    const pages = at === 1 ? turnedPages() : phonePages();
    const groups = [['turned-pages', pages, turnedStyle, at === 1 ? 420 : 210], ['turned-scrolled', scrolledTurnedPages(), scrolledStyle, 50]];
    for (const [file, items, style, count] of groups) {
      const ref = reference(file + (at === 1 ? '' : '-' + at));
      assert.deepEqual([ref.agent, ref.cell, ref.scale, ref.style], ['Chrome/159', cell, at, style]);
      assert.equal(ref.cases.length, count);
      assert.deepEqual(ref.cases.map(({ html }) => html), items.map(({ html }) => html));
      for (const [i, { pixels, hits, size, scroll, boxes }] of ref.cases.entries()) {
        assert.equal(pixels.reduce((sum, [n]) => sum + n, 0), cell[1] * at);
        for (const [, row] of pixels) {
          let width = 0;
          for (let j = 0; j < row.length; j += 2) width += row[j];
          assert.equal(width, cell[0] * at);
        }
        if (at === 1) {
          assert.equal(ref.step, 8);
          assert.equal(hits.length, cell[0] * cell[1] / 64);
          if (file === 'turned-pages') assert.ok(size.length === 2 && size.every(Number.isFinite));
        }
        if (file !== 'turned-scrolled') continue;
        const [asked, reached] = [items[i], { scroll, boxes }].map(place => [...place.scroll, ...place.boxes.flat()]);
        assert.equal(reached.length, asked.length);
        assert.ok(asked.every((px, j) => px === 1000 ? reached[j] > 0 && reached[j] < px : Math.abs(px - reached[j]) < .5), file + ' ' + i);
      }
    }
  }
});

// 글꼴에 따라 달라지는 글자 영역을 뺀다. 화살표와 말풍선의 꼬리, 재생 표시 등은 비교에 남긴다.
const shared = [[18, 20, 200, 58], [40, 216, 200, 242], [20, 410, 40, 476], [64, 418, 220, 470], [100, 494, 260, 524]];
const texts = {
  initial: [...shared, [250, 18, 336, 66], [28, 78, 250, 126], [28, 160, 200, 186]],
  changed: [...shared, [250, 12, 342, 66], [28, 78, 250, 102], [28, 138, 260, 186]],
};

for (const platform of ['android', 'ios']) {
  test(platform + ' · 화면을 바꾸기 전과 후의 도형을 같은 배율로 그린 Chrome과 비교한다', () => {
    const { scale: at, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const label = platform + ' ' + state;
      const screens = loadScreens(proof, platform, state);
      const hidden = textAreas(proof, platform, state, texts[state]);
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, 530], hidden, 3);
      assert.ok(compared > (platform === 'ios' ? 1_500_000 : 970_000), label + ' ' + compared);
      assert.ok(different.length < 800, label + ' ' + different.length);
      const large = different.filter(([, , d]) => d > 24);
      assert.ok(large.length <= 50, label + ' ' + large.length);
      // 큰 차이는 화살표와 삼각형의 귀퉁이, 두 언덕이 만나는 자리에서만 허용한다.
      for (const [x, y, d] of large) {
        const inside = (l, t, r, b) => x >= l * at && x < r * at && y >= t * at && y < b * at;
        assert.ok(d <= 60 && (inside(310, 82, 328, 182) || inside(80, 302, 110, 338) || inside(182, 342, 190, 364)), label + ' ' + [x, y, d]);
      }
      const initial = state === 'initial';
      for (const [x, y, color] of [[47, 303, 'f6ad55'], [initial ? 313 : 217, initial ? 303 : 335, 'f6ad55'],
        [initial ? 61 : 189, 256, '244878'], [28, 384, initial ? '2f855a' : 'c9507a']]) {
        const pixel = screens.device.getPixel(Math.round(x * at), origin + Math.round(y * at));
        const expected = color.match(/../g).map(hex => parseInt(hex, 16));
        assert.ok(expected.every((channel, i) => Math.abs(channel - pixel[i]) <= 2), label + ' ' + [x, y, pixel]);
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 36, texts: 10, changes: 7, folder: 'c23' });

for (const platform of ['android', 'ios']) {
  test(platform + ' · 옆으로 민 거리만큼 회전한 목록의 색 경계가 옮겨 가고 문서는 움직이지 않는다', () => {
    const { scale: at, origin } = platforms[platform];
    const path = proof + 'drag/' + platform;
    const first = JSON.parse(read(path + '.json'));
    assert.equal(first.inputSha256, sha(read(fixture + '-scroll.html')));
    assert.equal(first.sourceSha256, sha(read('examples/bootstrap/root-app.js')));
    assert.equal(first.scale, at);
    assert.deepEqual(first.origin, [0, origin]);
    assert.match(first.installedSha256, /^[0-9a-f]{64}$/);
    const observe = suffix => {
      const report = JSON.parse(read(path + suffix + '.json'));
      const png = read(path + suffix + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.installedSha256, first.installedSha256);
      assert.match(report.draw, /status=0 presented boxes=8 .*document_revision=2 render_tree_revision=2 /);
      assert.match(report.draw, / page_scroll_px=0,0 page_scroll_limit_px=0,[1-9]\d* /);
      const position = report.draw.match(/ scroll_boxes_px=0,(\d+)\/0,(\d+) /);
      assert.ok(position, report.draw);
      const [, moved, limit] = position;
      assert.ok(Math.abs(Number(limit) - 228 * at) <= 1);
      const screen = decodeRgbaPng(png);
      assert.deepEqual([screen.width, screen.height], first.screen);
      // 변환 원점은 (170,146)이다. 첫 두 색의 경계는 중심에서 왼쪽으로 (90-66)×1.5만큼 떨어진 곳이다.
      const y = origin + Math.round(146 * at);
      const blue = x => {
        const [r, g, b] = screen.getPixel(x, y);
        return r === 36 && g === 72 && b === 120;
      };
      let x = Math.round(71 * at);
      while (x < Math.round(269 * at) && !blue(x)) ++x;
      assert.ok(blue(x));
      assert.ok(Math.abs(x - (134 * at + Number(moved) * 1.5)) <= 2, suffix + ' ' + [x, moved]);
      return Number(moved) / at;
    };
    assert.equal(observe(''), 0);
    const right = observe('-right');
    assert.ok(right >= 65 && right <= 85, String(right));
    assert.ok(observe('-left') <= 5);
  });
}
