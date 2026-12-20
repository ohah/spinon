import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-inline-png/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-inline-png.json'));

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

function ink(image, scale, origin) {
  const x = css => Math.floor(origin[0] + css * scale);
  const y = css => Math.floor(origin[1] + css * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const extent = (left, right, top, end, has) => runs(top, end, py => {
    for (let px = x(left); px < x(right); ++px) if (has(...rgb(px, py))) return true;
    return false;
  });
  const dark = (r, g, b) => r < 55 && g < 78 && b < 105;
  return runs(y(0), y(375), py => rgb(x(289), py).every(c => c >= 254)).map(([top, end], i) => {
    const [left, right] = [[56, 112], [148, 204], [148, 204], [192, 248]][i];
    const large = extent(left, right, top, end, dark);
    const small = i === 1 || i === 2 ? extent(104, 132, top, end, dark) : [];
    const pixels = extent(19, 23, top, end, (r, g, b) => i === 3 ?
      (r < 65 && b > 165) : (r > 235 && b < 100));
    const sample = (cx, dy) => rgb(x(cx), top + Math.floor(dy * scale));
    const colors = i === 3 ? [[20, 8], [24, 32], [104, 64], [132, 12], [167, 60]].map(a => sample(...a)) :
      [0.25, 0.75].flatMap(fx => [0.25, 0.75].map(fy => {
        const [[a,b]] = pixels;
        return rgb(x(16 + (i === 0 ? 24 : 72) * fx), Math.floor(a + (b - a) * fy));
      }));
    return {top, end, pixels, small, large, colors};
  });
}

const chrome = ink(decodeRgbaPng(proof('chrome.png')), 1, [0, 0]);
test('Chrome에서 읽은 이미지 크기, 현재 줄과 다음 블록의 위치를 확인한다', () => {
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-inline-png.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  assert.deepEqual(reference.natural, [[24, 16], [24, 16], [24, 16], [24, 12], [24, 16]]);
  assert.deepEqual(chrome.map(r => [r.top, r.end]), [[16, 64], [76, 154], [166, 226], [238, 322]]);
  for (const [data, width, rule] of [[reference.narrow, 72, 334], [reference.wide, 108, 382]]) {
    const { frames, baselines } = data;
    assert.deepEqual(frames[6].slice(2), [width, width * 2 / 3]);
    for (const [img, text, line] of [[1, 2, 0], [6, 5, 0], [9, 10, 1], [13, 15, 0], [14, 15, 0]]) {
      assert.equal(frames[img][1] + frames[img][3], baselines[text][line]);
    }
    assert.deepEqual(frames[16], [16, rule, 304, 6]);
  }
  assert.deepEqual(chrome[0].colors, [[255, 255, 64], [255, 0, 64], [0, 255, 64], [0, 0, 64]]);
  assert.deepEqual(chrome[3].colors, [[255, 227, 180], [24, 32, 232], [209, 214, 51], [0, 255, 64], [0, 0, 64]]);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 화면에서 이미지 크기와 글자 정렬, 여백, 잘림을 확인한다', () => {
    const report = JSON.parse(proof(platform + '.json'));
    const bytes = proof(platform + '.png');
    const image = decodeRgbaPng(bytes);
    const android = platform === 'android';
    const { origin, scale } = report;
    assert.equal(report.inputSha256, reference.inputSha256);
    assert.equal(sha(bytes), report.captureSha256);
    assert.deepEqual([image.width, image.height], report.screen);
    assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
    assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
    assert.equal(scale, android ? 2.625 : 3);
    assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
    assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=19 /);
    assert.match(report.draw, /status=0 presented boxes=19 .*runtime_image_count=5 image_draw_count=5 runtime_text_count=7 glyph_batch_draw_count=7\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    assert.equal(rows.length, 4);
    for (const [i, row] of rows.entries()) {
      const { top, pixels, large, small, colors } = row;
      const near = (a, b) => assert.ok(Math.abs(a - b) <= 1, JSON.stringify({i, a, b, row}));
      near(top - (i === 0 ? origin[1] : rows[i - 1].end), (i === 0 ? 16 : 12) * scale);
      assert.equal(pixels.length, 1);
      const [[start, end]] = pixels;
      near(end - start, (i === 0 ? 16 : 48) * scale);
      if (i === 3) near(start - top, 24 * scale);
      assert.equal(large.length, 1);
      near(large[0][1], end);
      if (i === 1 || i === 2) {
        assert.equal(small.length, 2);
        near(small[i - 1][1], end);
        near(small[1][1] - small[0][1], 24 * scale);
      }
      const target = chrome[i].colors;
      assert.equal(colors.length, target.length);
      for (const [j, pixel] of colors.entries()) {
        assert.ok(pixel.every((v, k) => Math.abs(v - target[j][k]) <= 2),
          JSON.stringify({i, j, pixel, expected: target[j]}));
      }
    }
  });
}
