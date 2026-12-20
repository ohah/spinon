import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { gridMeasurements, inspect, near, read, sha } from './flex-grid-width-checks.mjs';

const {proof, html, reference, mobile, checkChrome} = gridMeasurements('flex-grid-minmax-rows', 176);

test('minmax() 행의 하한·상한과 줄바꿈을 Chrome 화면과 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.narrow.tracks,
    ['88px 32px', '72px 28px', '72px 48px', '72px 32px', '92px 28px']);
  assert.deepEqual(reference.wide.tracks,
    ['88px 32px', '48px 28px', '60px 60px', '72px 32px', '92px 28px']);
  assert.equal(reference.edgeCases.length, 940);
  assert.equal(new Set(reference.edgeCases.map(entry => entry.scene)).size, 940);
  checkChrome((i, size) => (size === 176 ? [4, 4, 4, 3, 4] : [2, 3, 2, 3, 2])[i],
    i => i === 0 || i === 3 ? 0 : 1);
});

for (const platform of ['android', 'ios']) {
  for (const size of [176, 304]) {
    test(platform + '에서 Flex 너비 ' + size + 'px의 minmax() 행과 줄바꿈을 확인한다', () => {
      const {image, scale, origin} = mobile(platform, size);
      const {rows, after} = inspect(image, scale, origin);
      const chrome = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0]);
      // 고정한 에뮬레이터와 시뮬레이터에서 측정한 한 줄의 물리 픽셀 너비입니다.
      const lineWidth = platform === 'android' ? 152 : 160;
      rows.forEach(({top, track, pictures, large, small, cells, label, column}, i) => {
        near(top - (i ? rows[i - 1].end : origin[1]), (i ? 12 : 16) * scale);
        assert.equal(large.length, 1);
        assert.equal(cells.length, 2);
        const lines = size === 176 && i !== 3 ? 2 : 1;
        assert.equal(small.length, lines + 1);
        near(label[1] - label[0], 56 * scale);
        near(label[0] - column[1], 16 * scale);
        const width = column[1] - column[0];
        if (i !== 3) near(column[0] - origin[0], 72 * scale);
        if (i === 1) {
          // 고정 상한은 공간이 있으면 한 줄의 글자 폭보다 커질 수 있습니다.
          near(width, (size === 176 ? 48 : 64) * scale);
        } else if (i === 3) {
          near(column[1] - origin[0], 200 * scale);
          near(width, lineWidth);
        } else if (i === 4) {
          near(width, (size - 128) * scale);
        } else {
          near(width, size === 176 ? 48 * scale : lineWidth);
        }
        near(large[0][1], pictures[i === 0 || i === 3 ? 0 : 1].b);
        for (let k = 1; k < lines; ++k) near(small[k][1] - small[k - 1][1], 24 * scale);
        pictures.forEach(({a, b, span, colors}, j) => {
          const ref = chrome.rows[i].pictures[j];
          assert.equal(span.length, 1);
          near(span[0][0] - origin[0], ref.span[0][0] * scale);
          near(span[0][1] - origin[0], ref.span[0][1] * scale);
          near(b - a, (ref.b - ref.a) * scale);
          const firstLine = i === 0 || i === 3;
          const line = j ? lines : firstLine ? 0 : lines - 1;
          near(small[line][1], b);
          const [start, end] = cells[j];
          near(end - start, (j ? 1 : lines) * 24 * scale);
          for (const [index, c] of colors.flat().entries()) {
            assert.ok(Math.abs(c - ref.colors.flat()[index]) <= 2);
          }
        });
      });
      near(after[0] - rows.at(-1).end, 12 * scale);
      near(after[1] - after[0], 6 * scale);
      const heights = [[88, 32], [48, 28], [60, 60], [72, 32], [92, 28]];
      for (const [i, {track, cells, pictures}] of rows.entries()) {
        const [first, second] = heights[i];
        near(track[1] - track[0], (first + 8 + second) * scale);
        const firstLine = i === 0 || i === 3;
        if (firstLine) {
          near(pictures[0].a, track[0]);
          near(cells[1][0] - track[0], (first + 8) * scale);
        } else {
          near(cells[0][1] - track[0], first * scale);
          near(cells[1][1], track[1]);
        }
      }
    });
  }
}
