import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { gridMeasurements, inspect, near, read, runs, sha } from './flex-grid-width-checks.mjs';

const {proof, html, reference, mobile, checkChrome} = gridMeasurements('flex-grid-auto-width', 216);


test('두 Flex 너비에서 Chrome이 기록한 행과 글자, PNG를 다시 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.narrow.tracks,
    ['48px 48px', '72px 64px', '72px 64px', '48px 24px', '48px 24px']);
  assert.deepEqual(reference.wide.tracks,
    ['48px 48px', '116px 108px', '72px 140px', '48px 24px', '48px 24px']);
  assert.equal(reference.edgeCases.length, 220);
  assert.equal(new Set(reference.edgeCases.map(entry => entry.scene)).size, 220);
  checkChrome((i, size) => i === 3 || (i === 2 && size === 216) ? 3 : 2, i => i === 2 ? 1 : 0);
});

for (const platform of ['android', 'ios']) {
  for (const size of [216, 304]) {
    test(platform + '에서 Flex 너비 ' + size + 'px의 두 행과 바깥 문단을 맞춘다', () => {
      const {image, scale, origin} = mobile(platform, size);
      const {rows, after} = inspect(image, scale, origin);
      const chrome = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0]);
      rows.forEach(({top, track, pictures, large, small, cells, label, column}, i) => {
        near(top - (i ? rows[i - 1].end : origin[1]), (i ? 12 : 16) * scale);
        assert.equal(large.length, 1);
        assert.equal(cells.length, 2);
        const lines = i === 3 || (i === 2 && size === 216) ? 2 : 1;
        assert.equal(small.length, lines + 1);
        near(label[1] - label[0], 56 * scale);
        near(label[0] - column[1], 16 * scale);
        near(column[0] - origin[0], (i === 1 ? 24 + (size - 72) / 2 : i === 2 ? 96 : 72) * scale);
        if (i !== 2 || size === 216) {
          const gridWidth = [104, size - 72, 144, 80, 80][i];
          near(column[1] - origin[0], (16 + gridWidth) * scale);
        } else {
          // 시스템 글꼴의 H 네 글자가 한 줄에 들어가는 최대 콘텐츠 너비입니다.
          assert.ok(column[1] - column[0] > 64 * scale && column[1] - column[0] <= 152 * scale);
        }
        near(large[0][1], pictures[i === 0 || i === 3 ? 0 : 1].b);
        if (lines === 2) near(small[1][1] - small[0][1], 24 * scale);
        pictures.forEach(({a, b, span, colors}, j) => {
          const ref = chrome.rows[i].pictures[j];
          assert.equal(span.length, 1);
          near(span[0][0] - origin[0], ref.span[0][0] * scale);
          near(span[0][1] - origin[0], ref.span[0][1] * scale);
          near(b - a, (ref.b - ref.a) * scale);
          near(small[j ? lines : i === 2 ? lines - 1 : 0][1], b);
          const [start, end] = cells[j];
          near(end - start, (j ? 1 : lines) * 24 * scale);
          for (const [index, c] of colors.flat().entries()) {
            assert.ok(Math.abs(c - ref.colors.flat()[index]) <= 2);
          }
        });
      });
      near(after[0] - rows.at(-1).end, 12 * scale);
      near(after[1] - after[0], 6 * scale);
      // 첫 셀의 실제 아래쪽으로 글꼴마다 다른 기준선 아래 공간을 포함합니다.
      const [equal, percent, auto, fixed, intrinsic] = rows;
      near(equal.cells[1][0] - equal.cells[0][1], 8 * scale);
      near(equal.track[1] - equal.cells[1][0], equal.cells[0][1] - equal.track[0]);
      near(percent.cells[0][1] - percent.track[0], (percent.track[1] - percent.track[0]) * 0.60);
      // 60% 배정 뒤 남은 높이가 한 줄보다 작으면 둘째 행의 글자가 Grid 아래로 나옵니다.
      near(percent.cells[1][1], Math.max(percent.track[1], percent.cells[0][1] + (8 + 24) * scale));
      for (const row of [auto, intrinsic]) {
        near(row.cells[1][0] - row.cells[0][1], 8 * scale);
        near(row.cells[1][1], row.track[1]);
      }
      near(fixed.cells[1][0] - fixed.cells[0][1], 8 * scale);
      near(fixed.track[1] - fixed.cells[1][0], 36 * scale);
      near(intrinsic.pictures[0].a - intrinsic.track[0], 6 * scale);
    });
  }
}

test('여러 fr 열에서 한 줄 너비와 이미지의 최소 너비 중 큰 값을 쓴다', () => {
  const data = JSON.parse(proof('span', 'chrome.json'));
  assert.equal(sha(read('tests/fixtures/css/c10/flex-grid-auto-width-span.html')), data.inputSha256);
  assert.equal(data.fontSha256, reference.fontSha256);
  assert.deepEqual(data.tracks, ['180px', '84px 84px', '112px 56px', '56px 112px', '52px 52px 52px']);
  const before = JSON.parse(proof('span', 'ios-before.json'));
  assert.equal(data.inputSha256, before.inputSha256);
  const original = proof('span', 'ios-before.png');
  assert.equal(sha(original), before.captureSha256);
  for (const platform of ['chrome', 'android', 'ios']) {
    const {image, scale, origin} = platform === 'chrome'
      ? {image: decodeRgbaPng(proof('span', 'chrome.png')), scale: 1, origin: [0, 0]}
      : mobile(platform, 'span');
    const color = (x, y) => image.getPixel(x, y);
    const x = css => Math.floor(origin[0] + css * scale);
    const y = css => Math.floor(origin[1] + css * scale);
    const green = (x, y) => {
      const [r, g, b] = color(x, y);
      return Math.abs(r - 181) <= 2 && Math.abs(g - 243) <= 2 && Math.abs(b - 220) <= 2;
    };
    const blocks = runs(y(0), y(590), py => {
      const [r, g, b] = color(x(318), py);
      return Math.min(r, g, b) >= 254;
    });
    assert.equal(blocks.length, 5);
    let single;
    for (const [index, [start, end]] of blocks.entries()) {
      // 위쪽 글자 셀의 시작선에서 열 전체에 걸친 배경과 다음 항목까지의 거리를 잽니다.
      const first = runs(start, end, py => green(x(18), py))[0][0];
      const [span] = runs(x(10), x(267), px => green(px, first));
      near(span[0], origin[0] + 16 * scale);
      const width = span[1] - span[0];
      if (index === 0) {
        single = width;
        if (platform === 'chrome') assert.equal(single, 180);
        else assert.ok(single > 90 * scale && single < 108 * scale);
      }
      // 첫 열의 이미지가 48px이고 열 간격은 12px입니다. 첫 열의 fr 비율에 따라 최소 너비가 달라집니다.
      const minima = [0, 48 * 2 + 12, 48 * 3 / 2 + 12, 48 * 3 + 12, 48 * 3 + 24];
      near(width, Math.max(single, minima[index] * scale));
      const text = runs(first, end, py => {
        for (let px = span[0]; px < span[1]; ++px) {
          if (green(px, py)) return true;
        }
        return false;
      });
      near(text[0][1] - first, 24 * scale);
      if (platform === 'ios' && index === 2) {
        // 같은 위치에서 수정 전에는 H 다섯 글자 중 마지막 글자만 다음 줄로 넘어갔습니다.
        const old = decodeRgbaPng(original);
        const spans = runs(first, end, py => {
          for (let px = span[0]; px < span[1]; ++px) {
            const [r, g, b] = old.getPixel(px, py);
            if (r < 55 && g < 78 && b < 105) return true;
          }
          return false;
        });
        assert.equal(spans.length, 2);
        near(spans[1][0] - spans[0][0], 24 * scale);
      }
      const letters = runs(span[0], span[1], px => {
        for (let py = first; py < text[0][1]; ++py) {
          const [r, g, b] = color(px, py);
          if (r < 55 && g < 78 && b < 105) return true;
        }
        return false;
      });
      assert.equal(letters.length, 5);
      const labelStart = runs(x(100), x(318), px => {
        const [r, g, b] = color(px, start + 1);
        return Math.abs(r - 167) <= 2 && Math.abs(g - 214) <= 2 && b > 252;
      })[0][0];
      near(labelStart - span[1], 16 * scale);
    }
  }
});
