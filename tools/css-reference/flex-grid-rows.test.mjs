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


const name = 'flex-grid-rows';
const proof = (height, file) => read('spec/internal/evidence/' + name + '/' + height + '/' + file);
const html = read('tests/fixtures/css/c10/' + name + '.html').toString();
const reference = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
const grids = [1, 8, 15, 23, 30];

function inspect(image, scale, origin) {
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
      const width = j ? 24 : 48;
      const span = runs(x(10), x(80), px => rgb(px, a + Math.floor(4 * scale))[2] < 120);
      const colors = [0.25, 0.75].flatMap(fx => [0.25, 0.75].map(fy =>
        rgb(x(16 + width * fx), a + Math.floor((b - a) * fy))));
      return {a, b, span, colors};
    });
    return {top, end, track: tracks[i], large, small, pictures, cells: cells.slice(i * 2, i * 2 + 2)};
  });
  return {rows, after: after[0]};
}

test('두 높이에서 Chrome이 기록한 행과 글자, PNG를 다시 대조한다', () => {
  assert.equal(sha(Buffer.from(html)), reference.inputSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), reference.fontSha256);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.deepEqual(reference.short.tracks,
    ['48px 48px', '41.5938px 54.4062px', '70px 26px', '62px 36px', '44px 52px']);
  assert.deepEqual(reference.tall.tracks,
    ['58px 58px', '49.5938px 66.4062px', '85px 31px', '80px 36px', '44px 72px']);
  assert.equal(reference.edgeCases.length, 132);
  assert.equal(reference.edgeCases[65].tracks, '48px 22px');
  for (const [height, {frames, baselines}] of [[104, reference.short], [124, reference.tall]]) {
    const {rows, after} = inspect(decodeRgbaPng(proof(height, 'chrome.png')), 1, [0, 0]);
    assert.deepEqual(after, [frames[36][1], frames[36][1] + 6]);
    rows.forEach(({track, pictures, small, large, cells}, i) => {
      const grid = grids[i];
      const y = frames[grid][1];
      assert.deepEqual(track, [y, y + height]);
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
      assert.equal(baselines[grid + 5][0], pictures[outer].b);
    });
  }
});

function mobile(platform, height) {
  const android = platform === 'android';
  const info = JSON.parse(proof(height, platform + '.json'));
  const bytes = proof(height, platform + '.png');
  const image = decodeRgbaPng(bytes);
  const span = height === 'span';
  const input = span ? read('tests/fixtures/css/c10/flex-grid-row-span.html')
    : Buffer.from(html.replace('height:104px', 'height:' + height + 'px'));
  assert.equal(sha(input), info.inputSha256);
  assert.equal(sha(bytes), info.captureSha256);
  assert.deepEqual([image.width, image.height], info.screen);
  assert.deepEqual(info.screen, android ? [1080, 2400] : [1206, 2622]);
  assert.deepEqual(info.origin, android ? [0, 128] : [0, 186]);
  assert.equal(info.scale, android ? 2.625 : 3);
  assert.equal(info.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(info.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  const [boxes, photos, paragraphs] = span ? [28, 4, 13] : [40, 10, 16];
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
  for (const height of [104, 124]) {
    test(platform + '에서 높이 ' + height + 'px의 두 행과 바깥 문단을 맞춘다', () => {
      const {image, scale, origin} = mobile(platform, height);
      const {rows, after} = inspect(image, scale, origin);
      const chrome = inspect(decodeRgbaPng(proof(height, 'chrome.png')), 1, [0, 0]);
      rows.forEach(({top, track, pictures, large, small, cells}, i) => {
        near(top - (i ? rows[i - 1].end : origin[1]), (i ? 12 : 16) * scale);
        near(track[1] - track[0], height * scale);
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
      // 글꼴마다 다른 첫 글자의 높이를 제외하고 셀의 배경으로 실제 행 위치를 잽니다.
      near(rows[0].cells[1][0] - rows[0].track[0], ((height - 8) / 2 + 8) * scale);
      near(rows[1].cells[0][1] - rows[1].track[0], height * 0.4 * scale);
      near(rows[2].cells[0][1] - rows[2].track[0], (height * 0.75 - 8) * scale);
      const fourth = rows[3];
      const minimum = fourth.cells[0][1] - fourth.track[0];
      near(fourth.cells[1][0] - fourth.track[0], Math.max(minimum, (height - 44) * scale) + 8 * scale);
      near(rows[4].pictures[0].a - rows[4].track[0], 6 * scale);
    });
  }
}

function inspectSpan(image, scale, origin) {
  const x = css => Math.floor(origin[0] + css * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const bars = (cx, has) => runs(origin[1], origin[1] + Math.floor(615 * scale), py => has(...rgb(x(cx), py)));
  const dark = (r, g, b) => r < 55 && g < 78 && b < 105;
  const ink = (left, right) => runs(origin[1], origin[1] + Math.floor(590 * scale), py => {
    for (let px = x(left); px < x(right); ++px) if (dark(...rgb(px, py))) return true;
    return false;
  });
  return {
    blocks: bars(316, (r,g,b) => Math.min(r,g,b) >= 254),
    pictures: bars(190, (r,g,b) => r > 235 && b < 105),
    small: ink(17, 94),
    pair: ink(184, 207).filter(([a]) => rgb(x(206), a)[2] > 110),
    large: ink(225, 274),
  };
}

test('Chrome에서 두 행에 걸친 셀의 시작 행과 끝 행을 구분한다', () => {
  const data = JSON.parse(proof('span', 'chrome.json'));
  const input = read('tests/fixtures/css/c10/flex-grid-row-span.html');
  assert.equal(sha(input), data.inputSha256);
  assert.deepEqual(data.tracks, [53, 65, 68, 71].map(i => reference.edgeCases[i].tracks));
  const {pictures} = inspectSpan(decodeRgbaPng(proof('span', 'chrome.png')), 1, [0, 0]);
  assert.equal(pictures.length, 4);
  pictures.forEach(([a, b], i) => {
    const [, y, , h] = data.frames[i * 6 + 4];
    assert.deepEqual([a, b], [y, y + h]);
  });
  assert.equal(pictures[1][1] - data.frames[6][1], 72);
});

for (const platform of ['android', 'ios']) {
  test(platform + '에서 두 행에 걸친 셀의 마지막 줄을 끝 행에서 정렬한다', () => {
    const {image, scale, origin} = mobile(platform, 'span');
    const {blocks, pictures, small, pair, large} = inspectSpan(image, scale, origin);
    assert.deepEqual([blocks.length, pictures.length, small.length, pair.length, large.length],
      [4, 4, 4, 8, 4]);
    blocks.forEach(([top], i) => {
      near(top - (i ? blocks[i - 1][1] : origin[1]), (i ? 32 : 16) * scale);
      near(pair[2 * i + 1][1] - pair[2 * i][1], 24 * scale);
      near(small[i][1], large[i][1]);
      near(pictures[i][1] - pictures[i][0], 16 * scale);
      near(small[i][1], i ? pictures[i][1] : pair[0][1]);
    });
    // 첫 행 48px와 간격 8px를 지나 두 번째 행의 16px 그림까지 도달해야 합니다.
    near(pictures[1][1] - blocks[1][0], 72 * scale);
  });
}
