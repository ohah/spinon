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

function ink(image, scale, origin, reference, wide = false) {
  const x = css => Math.floor(origin[0] + css * scale);
  const y = css => Math.floor(origin[1] + css * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const extent = (left, right, top, end, has) => runs(top, end, py => {
    for (let px = x(left); px < x(right); ++px) if (has(...rgb(px, py))) return true;
    return false;
  });
  const dark = (r, g, b) => r < 55 && g < 78 && b < 105;
  const frames = wide ? reference.wide.frames : reference.narrow.frames;
  return runs(y(0), y(wide ? 695 : 600), py => rgb(x(316), py).every(c => c >= 254)).map(([top, end], i) => {
    if (i === 6) {
      return {top, end, letters: extent(16, 40, top, end, dark),
        middle: extent(56, 82, top, end, dark), large: extent(257, 310, top, end, dark)};
    }
    const img = [2, 7, 12, 17, 23, 29][i];
    const [labelX] = frames[img + 2];
    const [textX, , textWidth] = frames[img + 1];
    const large = extent(labelX + 1, labelX + 55, top, end, dark);
    const small = extent(textX + 1, textX + textWidth - 1, top, end, dark);
    // 넓은 칸에서 한 줄로 합쳐질 때 두 번째 글자가 잘려도 줄 수는 그대로입니다.
    const glyphs = small.map(([a, b]) => runs(x(textX), x(textX + textWidth), px => {
      for (let py = a; py < b; ++py) if (dark(...rgb(px, py))) return true;
      return false;
    }).length);
    // 연두색 배경의 양 끝을 글자에 가리지 않은 모든 줄에서 측정합니다.
    const bands = runs(x(16), x(labelX), px => {
      for (let py = top; py < end; py++) {
        const [r, g, b] = rgb(px, py);
        if (Math.abs(r - 181) <= 2 && Math.abs(g - 243) <= 2 && Math.abs(b - 220) <= 2) return true;
      }
      return false;
    });
    const pixels = extent(19, 22, top, end, (r, g, b) =>
      i === 4 ? r < 65 && b > 165 : i === 5 ? r < 50 : r > 230 && b < 105);
    const [[a, b]] = pixels;
    const quarter = a + Math.floor((b - a) * 0.25);
    const span = runs(x(10), x(textX - 1), px => {
      const [r, g, blue] = rgb(px, quarter);
      return i === 4 ? g < 100 : blue < 120;
    });
    const sample = (cx, dy) => rgb(x(cx), a + Math.floor((b - a) * dy));
    const colors = i === 4 ? [22, 46, 82].flatMap(cx => [1 / 6, 5 / 6].map(dy => sample(cx, dy))) :
      [0.25, 0.75].flatMap(fx => [0.25, 0.75].map(fy => sample(16 + [24, 48, 48, 48, 72, 36][i] * fx, fy)));
    return {top, end, bands, pixels, small, glyphs, large, span, colors};
  });
}

export function checkGridPng(name, checkSizes, wide = false) {
  const proof = file => read('spec/internal/evidence/' + name + (wide ? '/wide/' : '/') + file);
  const reference = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
  const chrome = ink(decodeRgbaPng(proof('chrome.png')), 1, [0, 0], reference, wide);
  const size = wide ? reference.wide : reference.narrow;
  const meta = wide ? JSON.parse(proof('chrome.json')) : reference;

  test(name + (wide ? ' 넓은 ' : ' 기본 ') + 'PNG 크기, 글자 기준선과 뒤따르는 블록을 Chrome과 대조한다', () => {
    assert.equal(meta.inputSha256, sha(read('tests/fixtures/css/c10/' + name + (wide ? '-wide.html' : '.html'))));
    assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
    assert.deepEqual(reference.natural, [[24, 16], [24, 16], [24, 16], [24, 16], [24, 12], [24, 16]]);
    assert.deepEqual(chrome.slice(0, 6).map(r => [r.top, r.end]), [[16, 116], [128, 212], [224, 310],
      [322, 406], [418, 498], [510, 590]]);
    checkSizes(reference);
    if (wide) {
      assert.deepEqual(meta.frames.slice(0, 32), size.frames.slice(0, 32));
      assert.deepEqual(meta.frames[34], [16, 634, 0, 48]);
      assert.deepEqual(meta.ink, [[16, 636, 20, 20], [16, 660, 20, 20]]);
      assert.equal(chrome[6].letters.length, 2);
    }
    for (const { frames, baselines } of [reference.narrow, reference.wide]) {
      assert.deepEqual(frames[2].slice(2), [24, 16]);
      assert.deepEqual(frames[17].slice(2), [48, 32]);
      assert.deepEqual(frames[28], [0, 0, 0, 0]);
      for (const img of [2, 7, 12, 17, 23, 29]) {
        const bottom = frames[img][1] + frames[img][3];
        assert.equal(bottom, baselines[img + 2][0]);
        if (img !== 2) assert.equal(bottom, baselines[img + 1][img === 12 ? 1 : 0]);
      }
    }
    for (const [i, img] of [2, 7, 12, 17, 23, 29].entries()) {
      const [x, y, width, height] = size.frames[img];
      const [textX, , textWidth] = size.frames[img + 1];
      if (i === 1 || i === 2) {
        assert.deepEqual(chrome[i].glyphs, wide && i === 1 ? [2] : [1, 1]);
      }
      assert.deepEqual(chrome[i].bands, [[Math.round(textX), Math.round(textX + textWidth)]]);
      assert.deepEqual(chrome[i].span, [[x, x + width]]);
      assert.deepEqual(chrome[i].pixels, [[i === 4 ? y + 12 : y, y + height]]);
    }
    for (const row of chrome.slice(0, 4)) {
      assert.deepEqual(row.colors, [[255, 255, 64], [255, 0, 64], [0, 255, 64], [0, 0, 64]]);
    }
    assert.deepEqual(chrome[4].colors, [[24, 32, 232], [24, 214, 206], [98, 32, 170],
      [98, 214, 144], [209, 32, 77], [209, 214, 51]]);
    assert.deepEqual(chrome[5].colors, [[0, 255, 64], [0, 0, 64], [0, 255, 64], [0, 0, 64]]);
  });

  for (const platform of ['android', 'ios']) {
    test(name + (wide ? ' 넓은 ' : ' 기본 ') + platform + ' 화면에서 이미지 크기와 글자 정렬, 여백, 잘림을 확인한다', () => {
      const report = JSON.parse(proof(platform + '.json'));
      const bytes = proof(platform + '.png');
      const image = decodeRgbaPng(bytes);
      const android = platform === 'android';
      const { origin, scale } = report;
      assert.equal(report.inputSha256, meta.inputSha256);
      assert.equal(sha(bytes), report.captureSha256);
      assert.deepEqual([image.width, image.height], report.screen);
      assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
      assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
      assert.equal(scale, android ? 2.625 : 3);
      assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
      assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
      const boxes = wide ? 40 : 35;
      const texts = wide ? 16 : 13;
      assert.ok(report.boot.includes('BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=' + boxes + ' '));
      assert.ok(report.draw.includes('status=0 presented boxes=' + boxes + ' '));
      assert.ok(report.draw.trim().endsWith('runtime_image_count=6 image_draw_count=6 runtime_text_count=' +
        texts + ' glyph_batch_draw_count=' + texts));
      for (const field of ['document_revision', 'environment_revision', 'generation']) {
        const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
        assert.ok(token && report.draw.split(' ').includes(token), field);
      }
      const rows = ink(image, scale, origin, reference, wide);
      assert.equal(rows.length, wide ? 7 : 6);
      for (const [i, row] of rows.entries()) {
        const { top, pixels, large, small, colors } = row;
        const near = (a, b) => assert.ok(Math.abs(a - b) <= 1, JSON.stringify({i, a, b, row}));
        near(top - (i === 0 ? origin[1] : rows[i - 1].end), (i === 0 ? 16 : 12) * scale);
        if (i === 6) {
          assert.equal(row.letters.length, 2);
          assert.equal(row.middle.length, 1);
          assert.equal(large.length, 1);
          near(row.letters[1][1] - row.letters[0][1], 24 * scale);
          near(row.letters[1][1], row.middle[0][1]);
          near(row.letters[1][1], large[0][1]);
          continue;
        }
        assert.equal(pixels.length, 1);
        const [[start, end]] = pixels;
        near(end - start, (chrome[i].pixels[0][1] - chrome[i].pixels[0][0]) * scale);
        const [textX, , textWidth] = size.frames[[3, 8, 13, 18, 24, 30][i]];
        assert.equal(row.bands.length, 1);
        near(row.bands[0][0] - origin[0], textX * scale);
        near(row.bands[0][1] - origin[0], (textX + textWidth) * scale);
        assert.equal(row.span.length, 1);
        near(row.span[0][0] - origin[0], chrome[i].span[0][0] * scale);
        near(row.span[0][1] - origin[0], chrome[i].span[0][1] * scale);
        if (i === 4) near(start - top, 12 * scale);
        assert.equal(large.length, 1);
        near(large[0][1], end);
        const pair = i === 1 || i === 2;
        assert.deepEqual(row.glyphs, pair ? (wide ? [2] : [1, 1]) : [1]);
        if (i !== 0) near(small[i === 2 ? small.length - 1 : 0][1], end);
        if (small.length === 2) near(small[1][1] - small[0][1], 24 * scale);
        const target = chrome[i].colors;
        assert.equal(colors.length, target.length);
        for (const [j, pixel] of colors.entries()) {
          assert.ok(pixel.every((v, k) => Math.abs(v - target[j][k]) <= 2),
            JSON.stringify({i, j, pixel, expected: target[j]}));
        }
      }
    });
  }
}
