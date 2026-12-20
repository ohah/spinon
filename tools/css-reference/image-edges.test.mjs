import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const proof = file => read('spec/internal/evidence/image-edges/' + file);
const html = read('tests/fixtures/css/c18/image-edges.html');
const reference = JSON.parse(read('tests/fixtures/css/references/image-edges.json'));
const border = [36, 72, 120];
const padding = [255, 227, 180];
const white = [255, 255, 255];
const page = [237, 242, 247];
const blue = [167, 214, 255];
const palette = [
  [255, 255, 64],
  [0, 255, 64],
  [255, 0, 64],
  [0, 0, 64],
];
const same = (actual, expected) => expected.every((v, i) => Math.abs(actual[i] - v) <= 2);
const assertColor = (actual, expected) =>
  assert.ok(same(actual, expected), JSON.stringify({ actual, expected }));

function mobile(platform, size) {
  const android = platform === 'android';
  const report = JSON.parse(proof(size + '/' + platform + '.json'));
  const bytes = proof(size + '/' + platform + '.png');
  const image = decodeRgbaPng(bytes);
  const { origin, scale } = report;
  const input =
    size === 'grid'
      ? read('tests/fixtures/css/c18/image-edges-grid.html')
      : size === 'narrow'
        ? html
        : Buffer.from(html.toString().replace('width:72px;', 'width:108px;'));
  assert.match(report.installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(sha(input), report.inputSha256);
  assert.equal(sha(bytes), report.captureSha256);
  assert.deepEqual([image.width, image.height], report.screen);
  assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
  assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
  assert.equal(scale, android ? 2.625 : 3);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  const boxes = size === 'grid' ? 23 : 22;
  assert.ok(
    report.boot.includes(
      'BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=' + boxes + ' ',
    ),
  );
  assert.match(
    report.draw,
    size === 'grid'
      ? /status=0 presented boxes=23 .*runtime_image_count=4 image_draw_count=4 runtime_text_count=8 glyph_batch_draw_count=8\b/
      : /status=0 presented boxes=22 .*runtime_image_count=7 image_draw_count=7 runtime_text_count=6 glyph_batch_draw_count=6\b/,
  );
  for (const field of ['document_revision', 'environment_revision', 'generation']) {
    const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
    assert.ok(token && report.draw.split(' ').includes(token), field);
  }
  return { image, origin, scale };
}

// 스타일에서 읽은 콘텐츠 좌표와 원본의 3:2 비율로 그려질 사각형과 사분면 색을 정한다.
function visibleImage(i, [x, y, w, h]) {
  if (i === 7) return [x, y + 16, w, 64];
  if (i === 13) return [x + 24, y, 24, 16];
  if (i === 14) return [x, y + 2, 12, 8];
  return [x, y, w, h];
}

function inspect({ image, origin, scale }, size, browser) {
  const x = n => origin[0] + Math.floor(n * scale);
  const y = n => origin[1] + Math.floor(n * scale);
  const color = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const track = (n, rgb) => runs(y(0), y(720), py => same(color(x(n), py), rgb));
  const rows = track(304, white);
  const blocks = track(19, padding);
  const after = track(304, border);
  assert.equal(rows.length, 5);
  assert.equal(blocks.length, 1);
  assert.equal(after.length, 1);
  near(after[0][1] - after[0][0], 6 * scale);
  near(blocks[0][0] - rows.at(-1)[1], 12 * scale);
  near(after[0][0] - blocks[0][1], 12 * scale);

  const { frames, contents, baselines } = reference[size];
  const samples = [];
  for (const [row, indices] of [
    [0, [1]],
    [3, [4]],
    [6, [7]],
    [9, [10]],
    [12, [13, 14, 15]],
    [17, [17]],
  ]) {
    const block = row === 17;
    const k = row / 3;
    const [top, end] = block ? blocks[0] : rows[k];
    if (browser) {
      near(top, frames[row][1]);
      near(end - top, frames[row][3]);
    }
    if (!block) {
      near(top - (k ? rows[k - 1][1] : origin[1]), (k ? 12 : 16) * scale);
      const label = indices.at(-1) + 1;
      const [left, , width] = frames[label];
      const ink = runs(top, end, py => {
        for (let px = x(left); px < x(left + width); ++px) {
          const [r, g, b] = color(px, py);
          if (r < 55 && g < 78 && b < 105) return true;
        }
        return false;
      });
      assert.equal(ink.length, 1);
      const baseline = top + (baselines[label] - frames[row][1]) * scale;
      near(ink[0][1] - (browser ? 8 : 0), baseline);
      assertColor(color(x(left + width - 2), Math.floor(baseline - 4 * scale)), blue);
    }
    for (const i of indices) {
      const [left, frameY, width, height] = frames[i];
      const py = top + (frameY - frames[row][1]) * scale;
      const v = dy => Math.floor(py + dy * scale);
      const at = (cx, dy) => color(x(cx), v(dy));
      const [l, t, w, h] = visibleImage(i, contents[i]);
      const offset = t - frameY;
      const front = block ? padding : border;
      const right = left + width;
      // 가로 방향과 세로 방향의 경계를 모두 재서 여백 침범과 바깥쪽 잘림을 잡는다.
      const bounds = (a, b, test) => {
        const bands = runs(a, b, test);
        assert.equal(bands.length, 1, JSON.stringify({ i, bands }));
        return bands[0];
      };
      const [x0, x1] = bounds(x(left - 2), x(right + 2), px => same(color(px, v(2)), front));
      near(x0, left * scale + origin[0]);
      near(x1, right * scale + origin[0]);
      const [y0, y1] = bounds(v(-2), v(height + 2), line => same(color(x(left + 2), line), front));
      near(y0, py);
      near(y1, py + height * scale);
      if (!block) {
        const [a, b] = bounds(x(left), x(right), px => same(color(px, v(6)), padding));
        near(a - x0, 4 * scale);
        near(x1 - b, 8 * scale);
        const [c, d] = bounds(v(0), v(height), line => same(color(x(left + 6), line), padding));
        near(c - y0, 4 * scale);
        near(y1 - d, 6 * scale);
      }
      assertColor(at(left - 2, 4), left === 16 ? page : white);
      assertColor(at(right + 2, 4), block ? page : white);
      if (w === 0) {
        for (let line = v(5); line < v(height - 7); ++line) {
          for (let px = x(left + 5); px < x(right - 9); ++px) assertColor(color(px, line), padding);
        }
        continue;
      }
      const picture = rgb => !same(rgb, padding);
      const [a, b] = bounds(x(left + 6), x(right - 9), px => picture(color(px, v(offset + h / 4))));
      near(a, l * scale + origin[0]);
      near(b, (l + w) * scale + origin[0]);
      const [c, d] = bounds(v(6), v(height - 7), line => picture(color(x(l + w / 4), line)));
      near(c, py + offset * scale);
      near(d, py + (offset + h) * scale);
      for (let j = 0; j < 4; ++j) {
        const rgb = at(l + w * (j % 2 ? 0.75 : 0.25), offset + h * (j < 2 ? 0.25 : 0.75));
        assertColor(rgb, palette[i === 10 ? (j < 2 ? 1 : 3) : j]);
        samples.push(rgb);
      }
    }
  }
  return { samples, rows, after: after[0][0] };
}

for (const size of ['narrow', 'wide']) {
  const image = decodeRgbaPng(proof('chrome-' + size + '.png'));
  const chrome = () => inspect({ image, origin: [0, 0], scale: 1 }, size, true);
  test('Chrome ' + size + ' 이미지의 안쪽 좌표와 잘림을 확인한다', () => {
    assert.equal(reference.inputSha256, sha(html));
    assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
    assert.deepEqual(reference.viewport, [360, 780, 1]);
    assert.deepEqual([image.width, image.height], reference.viewport.slice(0, 2));
    assert.deepEqual(reference.natural, Array(8).fill([24, 16]));
    assert.equal(chrome().samples.length, 28);
  });
  for (const platform of ['android', 'ios']) {
    test(platform + ' ' + size + '의 테두리·글자·그림을 Chrome과 대조한다', () => {
      const { samples: expected } = chrome();
      const { samples: actual } = inspect(mobile(platform, size), size, false);
      assert.equal(actual.length, expected.length);
      actual.forEach((v, i) => assertColor(v, expected[i]));
    });
  }
}

for (const platform of ['android', 'ios']) {
  test(platform + '에서 두 번째 그림의 크기만큼 아래 상자가 이동한다', () => {
    const narrow = mobile(platform, 'narrow');
    const wide = mobile(platform, 'wide');
    const first = inspect(narrow, 'narrow', false);
    const last = inspect(wide, 'wide', false);
    const change = (reference.wide.frames[4][3] - reference.narrow.frames[4][3]) * narrow.scale;
    near(last.after - first.after, change);
    for (const [i, [top, end]] of first.rows.entries()) {
      near(last.rows[i][0] - top, i < 2 ? 0 : change);
      near(last.rows[i][1] - end, i === 0 ? 0 : change);
    }
  });
}

// Grid 내부와 바깥의 글자는 같은 테두리 하단을 공유합니다.
for (const platform of ['chrome', 'android', 'ios']) {
  test(platform + '에서 Grid 이미지와 빈 상자, 숨김, 분수 여백과 바깥 정렬을 확인한다', () => {
    const browser = platform === 'chrome';
    const { image, origin, scale } = browser
      ? { image: decodeRgbaPng(proof('chrome-grid.png')), origin: [0, 0], scale: 1 }
      : mobile(platform, 'grid');
    const { extra } = reference;
    assert.equal(sha(read('tests/fixtures/css/c18/image-edges-grid.html')), extra.inputSha256);
    if (browser) assert.deepEqual([image.width, image.height], reference.viewport.slice(0, 2));
    const x = n => origin[0] + Math.floor(n * scale);
    const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
    const bars = target =>
      runs(origin[1], origin[1] + Math.floor(500 * scale), py => same(rgb(x(280), py), target));
    // 첫 줄은 배경이 투명하다. 테두리 시작점과 다음 줄까지의 간격을 따로 확인한다.
    const first = runs(origin[1], origin[1] + Math.floor(80 * scale), py => same(rgb(x(18), py), border));
    assert.equal(first.length, 1);
    const firstEnd = first[0][0] + Math.round(extra.frames[0][3] * scale);
    const rows = [[first[0][0], firstEnd], ...bars(white)];
    const after = bars(border);
    assert.equal(rows.length, 6);
    assert.equal(after.length, 1);
    near(after[0][0] - rows[5][1], 12 * scale);
    near(after[0][1] - after[0][0], 6 * scale);
    for (const [k, i] of [2, 6, 9, 12, 15, 18].entries()) {
      const [start, end] = rows[k];
      near(start - (k ? rows[k - 1][1] : origin[1]), (k ? 12 : 16) * scale);
      const at = (cx, dy) => rgb(x(cx), Math.floor(start + dy * scale));
      const [left, , width, height] = extra.frames[i];
      if (browser) {
        const [, top, , rowHeight] = extra.frames[k ? i - 1 : 0];
        near(start, top);
        near(end, top + rowHeight);
      }
      if (i === 12) {
        for (let py = start; py < end; py++) {
          for (let px = x(16); px < x(52); px++) assertColor(rgb(px, py), white);
        }
        assertColor(at(54, 6), white);
        assertColor(at(57, 1), blue);
        assertColor(at(109, 6), blue);
        continue;
      }
      const edgeColor = i === 9 ? padding : border;
      const extent = runs(start, end, py => same(rgb(x(18), py), edgeColor));
      assert.equal(extent.length, 1);
      near(extent[0][0], start);
      near(extent[0][1] - start, height * scale);
      const horizontal = runs(x(12), x(left + width + 4), px => same(rgb(px, start + 2), edgeColor));
      assert.equal(horizontal.length, 1);
      near(horizontal[0][0], left * scale);
      near(horizontal[0][1], (left + width) * scale);
      const [l, t, w, h] = extra.contents[i];
      if (w === 0) {
        for (let py = start; py < extent[0][1]; py++) {
          for (let px = x(17); px < x(43); px++) assertColor(rgb(px, py), padding);
        }
      } else {
        const top = t - extra.frames[i][1];
        const ox = i === 18 ? l + 36 : l;
        const oy = i === 18 ? top + 16 : top;
        const ow = i === 18 ? 12 : w;
        const oh = i === 18 ? 16 : h;
        const band = runs(
          start,
          end,
          py => rgb(x(ox + ow / 4), py)[0] > 235 && rgb(x(ox + ow / 4), py)[2] < 100,
        );
        assert.equal(band.length, 1);
        const lineY = Math.floor(start + (oy + oh / 4) * scale);
        const line = runs(x(left), x(left + width), px => rgb(px, lineY)[2] < 100);
        assert.equal(line.length, 1);
        near(line[0][0], x(0) + ox * scale);
        near(line[0][1], x(0) + (ox + ow) * scale);
        near(band[0][0] - start, oy * scale);
        near(band[0][1] - start, (oy + oh) * scale);
        for (let j = 0; j < 4; ++j) {
          const pixel = at(ox + ow * (j % 2 ? 0.75 : 0.25), oy + oh * (j < 2 ? 0.25 : 0.75));
          assertColor(pixel, palette[i === 18 ? (j < 2 ? 0 : 2) : j]);
        }
        if (i === 18) {
          assertColor(at(l + 20, top + 20), padding);
          assertColor(at(l + w + 1, top + 24), padding);
        }
      }
      for (const j of i === 2 ? [3, 4] : [i + 1]) {
        const [labelX, , labelW] = extra.frames[j];
        const ink = runs(start, end, py => {
          for (let px = x(labelX); px < x(labelX + labelW); px++) {
            const [r, g, b] = rgb(px, py);
            if (r < 55 && g < 78 && b < 105) return true;
          }
          return false;
        });
        assert.equal(ink.length, 1);
        near(ink[0][1] - (browser ? 8 : 0), extent[0][1]);
        near((extra.baselines[j] - extra.frames[i][1]) * scale, extent[0][1] - start);
      }
    }
  });
}
