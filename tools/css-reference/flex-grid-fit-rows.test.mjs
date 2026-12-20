import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { gridMeasurements, inspect, near, read, runs, sha } from './flex-grid-width-checks.mjs';

const {proof, html, reference, mobile, checkChrome} = gridMeasurements('flex-grid-fit-rows', 176);

test('fit-content() 행의 자동 최소 높이와 줄바꿈을 Chrome 화면과 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.narrow.tracks,
    ['86px 32px', '72px 28px', '72px 48px', '80px 24px', '72px 48px']);
  assert.deepEqual(reference.wide.tracks,
    ['38px 32px', '48px 28px', '38px 82px', '80px 24px', '38px 82px']);
  assert.equal(reference.edgeCases.length, 1772);
  assert.equal(new Set(reference.edgeCases.map(entry => entry.scene)).size, 1772);
  checkChrome((i, size) => (size === 176 ? [4, 4, 4, 3, 4] : [2, 3, 2, 3, 2])[i],
    i => i === 0 || i === 3 ? 0 : 1);
});

test('자동 최소 높이를 해제하면 상한을 따르고 글자 높이는 유지한다', () => {
  const cases = reference.edgeCases;
  for (const [auto, zero, tracks] of [[36, 1060, '32px 24px'], [228, 1084, '58.5px 24px']]) {
    const source = cases[auto].scene;
    assert.equal(cases[zero].scene, source.replace('class="text">H H H H', 'class="text" style="min-height:0">H H H H'));
    assert.equal(cases[auto].tracks, '110px 24px');
    assert.equal(cases[zero].tracks, tracks);
    assert.deepEqual(cases[zero].frames[3], cases[auto].frames[3]);
    assert.deepEqual(cases[zero].baselines[3], cases[auto].baselines[3]);
    assert.ok(cases[zero].frames[1][3] < cases[auto].frames[1][3]);
  }
  const span = cases[1250];
  assert.equal(span.frames[1][3], 57.609375 + 8 + 42);
  assert.equal(span.frames[4][1], span.frames[1][1] + 57.609375 + 8);
});

for (const platform of ['android', 'ios']) {
  for (const size of [176, 304]) {
    test(platform + '에서 Flex 너비 ' + size + 'px의 fit-content() 행과 줄바꿈을 확인한다', () => {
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
      // 같은 그림에 맞춘 한 줄의 높이와 줄바꿈 시 추가되는 줄 상자의 높이입니다.
      const oneLine = platform === 'android' ? 37 : 39;
      const firstAligned = oneLine + (size === 176 ? 24 : 0);
      const lastAligned = size === 176 ? 48 : oneLine;
      const heights = [[firstAligned, 32], [lastAligned, 28], [lastAligned, 120 - lastAligned],
        [80, 24], [lastAligned, 120 - lastAligned]];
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

// 첫 줄 정렬, 마지막 줄 정렬 순으로 자동 최소 높이와 0을 대조한다.
for (const platform of ['Chrome', 'android', 'ios']) {
  test(platform + '에서 여러 행에 걸친 글과 그림을 각 행 상한과 대조한다', () => {
    const source = read('tests/fixtures/css/c10/flex-grid-fit-rows-span.html');
    const data = JSON.parse(proof('span', 'chrome.json'));
    assert.equal(sha(source), data.inputSha256);
    assert.equal(reference.fontSha256, data.fontSha256);
    assert.deepEqual(data.viewport, reference.viewport);
    const browser = platform === 'Chrome';
    const {image, scale, origin} = browser
      ? {image: decodeRgbaPng(proof('span', 'chrome.png')), scale: 1, origin: [0, 0]}
      : mobile(platform, 'span');
    const x = n => origin[0] + Math.floor(n * scale);
    const scan = (px, color) => runs(origin[1], origin[1] + Math.floor(740 * scale),
      y => color(...image.getPixel(x(px), y)));
    const ink = (left, right, [a, b]) => runs(a, b, py => {
      for (let px = x(left); px < x(right); px++) {
        const [r, g, b] = image.getPixel(px, py);
        if (r < 55 && g < 78 && b < 105) return true;
      }
      return false;
    });
    const tracks = scan(67, (r, g, b) => r > 250 && Math.abs(g - 218) <= 2 && Math.abs(b - 158) <= 2);
    const images = scan(21, (r, g, b) => r > 235 && b < 105);
    const green = (r, g, b) => Math.abs(r - 181) <= 2 && Math.abs(g - 243) <= 2 && b > 215;
    const paragraphs = scan(98, green);
    const tails = scan(51, green);
    const bar = scan(300, (r, g, b) => r < 50 && g < 90 && b > 105 && b < 130);
    const labels = scan(161, (r, g, b) => r > 164 && r < 170 && g > 211 && g < 217 && b > 250);
    for (const group of [tracks, images, paragraphs, tails, labels]) assert.equal(group.length, 4);
    assert.equal(bar.length, 1);
    near(bar[0][1] - bar[0][0], 6 * scale);
    const baseline = browser ? 18 : platform === 'android' ? 19 : 17;
    const firstHeight = 32 + 120 - baseline;
    const indices = [816, 828, 1250, 1298];
    tracks.forEach(([top, end], i) => {
      const sample = reference.edgeCases[indices[i]];
      const start = 4 + 6 * i;
      assert.equal(data.tracks[i + 1], sample.tracks);
      for (let j = 0; j < 6; ++j) {
        const [left, y, w, h] = sample.frames[j];
        const dy = data.frames[start][1] - sample.frames[0][1];
        assert.deepEqual(data.frames[start + j], [left, y + dy, w, h]);
        assert.deepEqual(data.baselines[start + j], sample.baselines[j]?.map(v => v + dy) ?? null);
      }
      const first = i % 2 === 0;
      const height = i < 2 ? (first ? firstHeight : 120) : 57.609375 + 8 + 42;
      const row = i < 2 ? height / 2 : 57.609375;
      near(end - top, height * scale);
      near(images[i][1] - images[i][0], 32 * scale);
      near(tails[i][1] - tails[i][0], 24 * scale);
      near(paragraphs[i][1] - paragraphs[i][0], 120 * scale);
      near(labels[i][1] - labels[i][0], 48 * scale);
      if (first) {
        near(images[i][0], top);
        near(paragraphs[i][0] + baseline * scale, images[i][1]);
        near(tails[i][0] - top, (row + 8) * scale);
      } else {
        near(images[i][1] - top, row * scale);
        near(paragraphs[i][1], end);
        near(tails[i][1], end);
      }
      // Ahem의 획은 기준선 아래까지 내려오므로 그림 하단과 직접 비교할 때 보정한다.
      const lines = ink(72, 100, paragraphs[i]);
      const tail = ink(16, 52, tails[i]);
      const label = ink(125, 160, labels[i]);
      assert.equal(lines.length, 5);
      assert.equal(tail.length, 1);
      assert.equal(label.length, 1);
      for (const [j, line] of lines.entries()) {
        near(line[1] - paragraphs[i][0], (baseline + (browser ? 4 : 0) + j * 24) * scale);
      }
      const aligned = first ? images[i][1] : tail[0][1] - (browser ? 4 : 0);
      near(label[0][1] - (browser ? 8 : 0), aligned);
      near(lines[first ? 0 : 4][1] - (browser ? 4 : 0), aligned);
      if (i === 2) assert.ok(paragraphs[i][1] > end);
      if (i === 3) assert.ok(paragraphs[i][0] < top);
      if (i) assert.ok(Math.min(top, paragraphs[i][0]) > Math.max(tracks[i - 1][1], paragraphs[i - 1][1]));
      if (browser) {
        near(top, data.frames[start + 1][1]);
        near(labels[i][0], data.frames[start + 5][1]);
      }
    });
    near(bar[0][0] - labels.at(-1)[1], 20 * scale);
  });
}
