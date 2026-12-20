import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { gridMeasurements, inspect, near, read, sha } from './flex-grid-width-checks.mjs';

const {proof, html, reference, mobile, checkChrome} = gridMeasurements('flex-grid-intrinsic-columns', 176);

test('내용 기반 열의 너비와 문단 기준선을 Chrome 화면과 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.narrow.tracks,
    ['48px 20px', '48px 100px', '48px 48px', '76px 100px', '48px 48px']);
  assert.deepEqual(reference.wide.tracks,
    ['48px 20px', '48px 100px', '48px 100px', '76px 100px', '48px 176px']);
  assert.equal(reference.edgeCases.length, 493);
  assert.equal(new Set(reference.edgeCases.map(entry => entry.scene)).size, 493);
  checkChrome((i, size) => i === 0 || (size === 176 && (i === 2 || i === 4)) ? 4 : 2,
    i => i === 0 || i === 3 ? 0 : 1);
});

for (const platform of ['android', 'ios']) {
  for (const size of [176, 304]) {
    test(platform + '에서 Flex 너비 ' + size + 'px의 내용 기반 열과 줄바꿈을 확인한다', () => {
      const {image, scale, origin} = mobile(platform, size);
      const {rows, after} = inspect(image, scale, origin);
      const chrome = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0]);
      // 고정한 에뮬레이터와 시뮬레이터에서 측정한 한 단어와 한 줄의 물리 픽셀 너비입니다.
      const [wordWidth, lineWidth] = platform === 'android' ? [42, 152] : [43, 160];
      rows.forEach(({top, track, pictures, large, small, cells, label, column}, i) => {
        near(top - (i ? rows[i - 1].end : origin[1]), (i ? 12 : 16) * scale);
        assert.equal(large.length, 1);
        assert.equal(cells.length, 2);
        const lines = i === 0 ? 3 : (size === 176 && (i === 2 || i === 4)) ? 2 : 1;
        assert.equal(small.length, lines + 1);
        near(label[1] - label[0], 56 * scale);
        near(label[0] - column[1], 16 * scale);
        const width = column[1] - column[0];
        const [maxStart, maxEnd] = rows[1].column;
        const maximum = maxEnd - maxStart;
        if (i !== 3) near(column[0] - origin[0], 72 * scale);
        if (i === 0) {
          near(width, wordWidth);
        } else if (i === 1) {
          near(maximum, lineWidth);
        } else if (i === 3) {
          near(column[1] - origin[0], 200 * scale);
          near(width, maximum);
        } else {
          const available = (size - 128) * scale;
          near(width, i === 4 ? available : Math.min(available, maximum));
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
      for (const [i, row] of rows.entries()) {
        if (i === 3) {
          near(row.cells[1][0] - row.track[0], 56 * scale);
          near(row.track[1] - row.cells[1][0], 36 * scale);
        } else {
          near(row.cells[1][0] - row.cells[0][1], 8 * scale);
          near(row.cells[1][1], row.track[1]);
        }
      }
    });
  }
}
