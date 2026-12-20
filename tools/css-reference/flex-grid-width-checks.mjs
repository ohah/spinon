import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

export const read = path => readFileSync(new URL('../../' + path, import.meta.url));
export const sha = bytes => createHash('sha256').update(bytes).digest('hex');

export function runs(start, end, present) {
  const intervals = [];
  for (let p = start; p < end; ++p) {
    if (!present(p)) continue;
    const previous = intervals.at(-1);
    if (previous && previous[1] === p) previous[1] = p + 1;
    else intervals.push([p, p + 1]);
  }
  return intervals;
}


export const near = (actual, expected) => assert.ok(Math.abs(actual - expected) <= 1,
  JSON.stringify({actual, expected}));

export function inspect(image, scale, origin) {
  const x = css => Math.floor(origin[0] + css * scale);
  const y = css => Math.floor(origin[1] + css * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const bars = (cx, match) => runs(origin[1], y(735), py => match(...rgb(x(cx), py)));
  const dark = (r, g, b) => r < 55 && g < 78 && b < 105;
  function band(start, end, left, right) {
    const hasInk = (py, match) => {
      for (let px = left; px < right; ++px) if (match(...rgb(px, py))) return true;
      return false;
    };
    // 획 중간에 안티앨리어싱 픽셀만 한 줄 남은 경우에도 획의 양 끝은 진한 픽셀로 측정합니다.
    return runs(start, end, py => hasInk(py, dark) ||
      (py > start && py + 1 < end && hasInk(py, (r, g, b) => r < 100 && g < 140 && b < 150)
        && hasInk(py - 1, dark) && hasInk(py + 1, dark)));
  }
  const orange = (r, g, b) => r > 250 && Math.abs(g - 218) <= 2 && Math.abs(b - 158) <= 2;
  const green = (r, g, b) => Math.abs(r - 181) <= 2 && Math.abs(g - 243) <= 2 && Math.abs(b - 220) <= 2;
  const blue = (r, g, b) => Math.abs(r - 167) <= 2 && Math.abs(g - 214) <= 2 && b > 252;
  const blocks = bars(18, (r, g, b) => Math.min(r, g, b) >= 254 || orange(r, g, b) || (r > 235 && b < 110));
  const tracks = bars(67, orange);
  const images = bars(21, (r, g, b) => r > 235 && b < 105);
  const after = bars(300, (r, g, b) => r < 50 && g < 90 && b > 105 && b < 130);
  assert.equal(blocks.length, 5);
  assert.equal(tracks.length, 5);
  assert.equal(images.length, 10);
  assert.equal(after.length, 1);
  const rows = blocks.map(([top, end], i) => {
    // 글자가 덮지 않은 곳까지 포함해 배경색의 양 끝을 찾습니다.
    function extent(match) {
      let left = image.width, right = 0;
      for (let py = top; py < end; py += Math.max(1, Math.floor(scale * 3))) {
        for (let px = x(68); px < x(326); ++px) {
          if (!match(...rgb(px, py))) continue;
          left = Math.min(left, px);
          right = Math.max(right, px + 1);
        }
      }
      assert.ok(right > left);
      return [left, right];
    }
    const label = extent(blue);
    const column = extent(green);
    const cells = runs(top, end, py => {
      // 최소 너비의 Ahem 글자가 셀을 가득 채워도 글자와 초록 배경 사이의 혼합색을 포함합니다.
      for (let px = column[0]; px < column[1]; ++px) {
        const [r, g, b] = rgb(px, py);
        if (green(r, g, b)) return true;
        const mix = (r - 20) / (181 - 20);
        if (scale === 1 && mix >= 0 && mix < 1 &&
            Math.abs(g - (42 + 201 * mix)) <= 2 && Math.abs(b - (70 + 150 * mix)) <= 2) return true;
      }
      return false;
    });
    const large = band(top, end, label[0], label[1]);
    const small = band(top, end, column[0], column[1]);
    const pictures = images.slice(2 * i, 2 * i + 2).map(([a, b], j) => {
      const width = j ? 24 : 48;
      const span = runs(x(10), x(66), px => rgb(px, a + Math.floor(4 * scale))[2] < 120);
      const colors = [0.25, 0.75].flatMap(fx => [0.25, 0.75].map(fy =>
        rgb(x(16 + width * fx), a + Math.floor((b - a) * fy))));
      return {a, b, span, colors};
    });
    return {top, end, track: tracks[i], large, small, pictures, cells, label, column};
  });
  return {rows, after: after[0]};
}

export function gridMeasurements(name, baseWidth) {
  const proof = (size, file) => read('spec/internal/evidence/' + name + '/' + size + '/' + file);
  const html = read('tests/fixtures/css/c10/' + name + '.html').toString();
  const reference = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
  const grids = [1, 8, 15, 23, 30];

  function mobile(platform, size) {
    const android = platform === 'android';
    const info = JSON.parse(proof(size, platform + '.json'));
    const bytes = proof(size, platform + '.png');
    const image = decodeRgbaPng(bytes);
    const input = size === 'span' ? read('tests/fixtures/css/c10/' + name + '-span.html')
      : Buffer.from(html.replace('width:' + baseWidth + 'px', 'width:' + size + 'px'));
    assert.equal(sha(input), info.inputSha256);
    assert.equal(sha(bytes), info.captureSha256);
    assert.deepEqual([image.width, image.height], info.screen);
    assert.deepEqual(info.screen, android ? [1080, 2400] : [1206, 2622]);
    assert.deepEqual(info.origin, android ? [0, 128] : [0, 186]);
    assert.equal(info.scale, android ? 2.625 : 3);
    assert.equal(info.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
    assert.match(info.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
    const [boxes, photos, paragraphs] = size === 'span' ? [32, 4, 15] : [40, 10, 16];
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

  function checkChrome(lineCount, baseline) {
    for (const [size, {frames, baselines}] of [[baseWidth, reference.narrow], [304, reference.wide]]) {
      const {rows, after} = inspect(decodeRgbaPng(proof(size, 'chrome.png')), 1, [0, 0]);
      assert.deepEqual(after, [Math.round(frames[36][1]), Math.round(frames[36][1]) + 6]);
      rows.forEach(({track, pictures, small, large, cells, label, column}, i) => {
        const grid = grids[i];
        const y = frames[grid][1];
        assert.deepEqual(track, [Math.round(y), Math.round(y + frames[grid][3])]);
        assert.equal(small.length, lineCount(i, size));
        for (const [actual, id] of [[label, grid + 5], [column, grid + 2]]) {
          const [x, , width] = frames[id];
          assert.deepEqual(actual, [Math.round(x), Math.round(x + width)]);
        }
        assert.equal(large.length, 1);
        for (const [j, {a, b, span, colors}] of pictures.entries()) {
          const image = grid + 1 + 2 * j;
          const [x, top, w, h] = frames[image];
          const line = baselines[image + 1][baseline(i)];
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
  }
  return {proof, html, reference, mobile, checkChrome};
}
