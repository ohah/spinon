import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

function runs(start, end, present) {
  const intervals = [];
  for (let p = start; p < end; ++p) {
    if (!present(p)) continue;
    const previous = intervals.at(-1);
    if (previous && previous[1] === p) previous[1] = p + 1;
    else intervals.push([p, p + 1]);
  }
  return intervals;
}


const name = 'flex-grid-intrinsic-rows';
const proof = (size, file) => read('spec/internal/evidence/' + name + '/' + size + '/' + file);
const html = read('tests/fixtures/css/c10/' + name + '.html').toString();
const reference = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
const grids = [1, 8, 15, 23, 30];

function inspect(image, scale, origin, size) {
  const x = css => Math.floor(origin[0] + css * scale);
  const y = css => Math.floor(origin[1] + css * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const bars = (cx, match) => runs(origin[1], y(735), py => match(...rgb(x(cx), py)));
  const dark = (r, g, b) => r < 55 && g < 78 && b < 105;
  const band = (start, end, left, right) => runs(start, end, py => {
    for (let px = x(left); px < x(right); ++px) if (dark(...rgb(px, py))) return true;
    return false;
  });
  const blocks = bars(316, (r, g, b) => Math.min(r, g, b) >= 254);
  const tracks = bars(84, (r, g, b) => r > 250 && Math.abs(g - 218) <= 2 && Math.abs(b - 158) <= 2);
  const images = bars(21, (r, g, b) => r > 235 && b < 105);
  const cells = bars(206, (r, g, b) =>
    Math.abs(r - 181) <= 2 && Math.abs(g - 243) <= 2 && Math.abs(b - 220) <= 2);
  const after = bars(300, (r, g, b) => r < 50 && g < 90 && b > 105 && b < 130);
  assert.equal(blocks.length, 5);
  assert.equal(tracks.length, 5);
  assert.equal(images.length, 10);
  assert.equal(cells.length, 10);
  assert.equal(after.length, 1);
  const rows = blocks.map(([top, end], i) => {
    const large = band(top, end, 225, 274);
    const small = band(top, end, i === 3 ? 184 : 96, 207);
    const pictures = images.slice(2 * i, 2 * i + 2).map(([a, b], j) => {
      const width = j ? 24 : size;
      const span = runs(x(10), x(80), px => rgb(px, a + Math.floor(4 * scale))[2] < 120);
      const colors = [0.25, 0.75].flatMap(fx => [0.25, 0.75].map(fy =>
        rgb(x(16 + width * fx), a + Math.floor((b - a) * fy))));
      return {a, b, span, colors};
    });
    return {top, end, track: tracks[i], large, small, pictures, cells: cells.slice(i * 2, i * 2 + 2)};
  });
  return {rows, after: after[0]};
}

test('두 이미지 너비에서 Chrome이 기록한 행과 글자, PNG를 다시 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.narrow.tracks,
    ['38px 38px', '38.5px 24px', '38px 24px', '62px 36px', '44px 24px']);
  assert.deepEqual(reference.wide.tracks,
    ['46px 46px', '42.8906px 27.1094px', '46px 24px', '70px 36px', '52px 24px']);
  assert.equal(reference.edgeCases.length, 164);
  assert.equal(new Set(reference.edgeCases.map(entry => entry.scene)).size, 164);
  for (const [size, {frames, baselines}] of [[48, reference.narrow], [60, reference.wide]]) {
    const {rows, after} = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0], size);
    assert.deepEqual(after, [Math.round(frames[36][1]), Math.round(frames[36][1]) + 6]);
    rows.forEach(({track, pictures, small, large, cells}, i) => {
      const grid = grids[i];
      const y = frames[grid][1];
      assert.deepEqual(track, [Math.round(y), Math.round(y + frames[grid][3])]);
      assert.equal(small.length, i === 3 ? 3 : 2);
      assert.equal(large.length, 1);
      for (const [j, {a, b, span, colors}] of pictures.entries()) {
        const image = grid + 1 + 2 * j;
        const [x, top, w, h] = frames[image];
        const line = baselines[image + 1][0];
        assert.equal(top + h, line);
        assert.deepEqual([a, b], [Math.round(top), Math.round(line)]);
        assert.deepEqual(span, [[x, x + w]]);
        const [, ty, , th] = frames[image + 1];
        assert.deepEqual(cells[j], [Math.round(ty), Math.round(ty + th)]);
        assert.deepEqual(colors, [[255,255,64], [255,0,64], [0,255,64], [0,0,64]]);
      }
      const outer = i === 0 || i === 3 ? 0 : 1;
      assert.equal(Math.round(baselines[grid + 5][0]), pictures[outer].b);
    });
  }
});

function mobile(platform, size) {
  const android = platform === 'android';
  const info = JSON.parse(proof(size, platform + '.json'));
  const bytes = proof(size, platform + '.png');
  const image = decodeRgbaPng(bytes);
  const input = Buffer.from(html.replace('width:48px', 'width:' + size + 'px'));
  assert.equal(sha(input), info.inputSha256);
  assert.equal(sha(bytes), info.captureSha256);
  assert.deepEqual([image.width, image.height], info.screen);
  assert.deepEqual(info.screen, android ? [1080, 2400] : [1206, 2622]);
  assert.deepEqual(info.origin, android ? [0, 128] : [0, 186]);
  assert.equal(info.scale, android ? 2.625 : 3);
  assert.equal(info.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(info.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  const [boxes, photos, paragraphs] = [40, 10, 16];
  assert.ok(info.boot.includes('BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=' + boxes + ' '));
  assert.ok(info.draw.includes('status=0 presented boxes=' + boxes + ' '));
  for (const field of ['document_revision', 'environment_revision', 'generation']) {
    const token = info.boot.split(' ').find(value => value.startsWith(field + '='));
    assert.ok(token && info.draw.split(' ').includes(token), field);
  }
  for (const [key, count] of Object.entries({runtime_image_count: photos, image_draw_count: photos,
    runtime_text_count: paragraphs, glyph_batch_draw_count: paragraphs})) {
    assert.ok(info.draw.split(' ').includes(key + '=' + count), key);
  }
  return {image, scale: info.scale, origin: info.origin};
}

const near = (actual, expected) => assert.ok(Math.abs(actual - expected) <= 1,
  JSON.stringify({actual, expected}));

for (const platform of ['android', 'ios']) {
  for (const size of [48, 60]) {
    test(platform + '에서 이미지 너비 ' + size + 'px의 두 행과 바깥 문단을 맞춘다', () => {
      const {image, scale, origin} = mobile(platform, size);
      const {rows, after} = inspect(image, scale, origin, size);
      const chrome = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0], size);
      rows.forEach(({top, track, pictures, large, small, cells}, i) => {
        near(top - (i ? rows[i - 1].end : origin[1]), (i ? 12 : 16) * scale);
        assert.equal(large.length, 1);
        assert.equal(small.length, i === 3 ? 3 : 2);
        near(large[0][1], pictures[i === 0 || i === 3 ? 0 : 1].b);
        if (i === 3) near(small[1][1] - small[0][1], 24 * scale);
        pictures.forEach(({a, b, span, colors}, j) => {
          const ref = chrome.rows[i].pictures[j];
          assert.equal(span.length, 1);
          near(span[0][0] - origin[0], ref.span[0][0] * scale);
          near(span[0][1] - origin[0], ref.span[0][1] * scale);
          near(b - a, (ref.b - ref.a) * scale);
          near(small[j ? small.length - 1 : 0][1], b);
          const [start, end] = cells[j];
          near(end - start, (i === 3 && !j ? 48 : 24) * scale);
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
      near(percent.cells[0][1] - percent.track[0], (percent.track[1] - percent.track[0]) * 0.55);
      // 55% 배정 뒤 남은 높이가 한 줄보다 작으면 둘째 행의 글자가 Grid 아래로 나옵니다.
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
