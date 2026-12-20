import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const proof = path => read('spec/internal/evidence/image-sampling/' + path);
const input = read('tests/fixtures/css/c18/image-sampling.html');
const update = read('tests/fixtures/css/c18/image-sampling-update.js');
const script = read('examples/bootstrap/root-app.js');
const ref = JSON.parse(read('tests/fixtures/css/references/image-sampling.json'));
const border = [36, 72, 120];
const padding = [248, 248, 248];
const palette = [[37, 44, 81], [255, 185, 56], [33, 205, 176], [243, 95, 108]];
const matches = (pixel, expected) => expected.every((c, i) => Math.abs(pixel[i] - c) <= 2);

function mobile(platform, state) {
  const path = state + '/' + platform;
  const report = JSON.parse(proof(path + '.json'));
  const bytes = proof(path + '.png');
  const android = platform === 'android';
  const changed = state === 'changed';
  const revision = changed ? 3 : 2;
  assert.equal(sha(input), report.inputSha256);
  assert.equal(sha(bytes), report.captureSha256);
  assert.equal(sha(changed ? Buffer.concat([script, Buffer.from('\n'), update]) : script), report.sourceSha256);
  for (const key of ['installedSha256', 'bundleSha256']) assert.match(report[key], /^[a-f0-9]{64}$/);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=28 /);
  assert.match(report.draw, /status=0 presented boxes=28 .*runtime_image_count=18 image_draw_count=18 runtime_text_count=1 glyph_batch_draw_count=1\b/);
  const token = key => report.boot.split(' ').find(t => t.startsWith(key + '='));
  for (const key of ['generation', 'document_revision', 'environment_revision']) {
    const value = token(key);
    assert.ok(value && report.draw.split(' ').includes(value), key);
  }
  assert.equal(token('document_revision'), 'document_revision=' + revision);
  assert.ok(report.draw.split(' ').includes('render_tree_revision=' + revision));
  assert.equal(report.scale, android ? 2.625 : 3);
  assert.deepEqual(report.origin, android ? [0, 128] : [0, 186]);
  const image = decodeRgbaPng(bytes);
  assert.deepEqual(report.screen, [image.width, image.height]);
  assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
  return { image, scale: report.scale, top: report.origin[1], bundle: report.bundleSha256 };
}

// 48px 원본은 같은 색의 3×3 픽셀을 한 칸으로 삼는다.
function sampleColors(row) {
  if (row !== 3) return palette;
  const yellow = palette[1].map(c => Math.round((c * 128 + 248 * 127) / 255));
  return [padding, yellow, ...palette.slice(2)];
}

function inspect({ image, scale, top }, changed) {
  const pixel = (x, y) => image.getPixel(x, y + top);
  const point = (x, y) => pixel(Math.floor(scale * x), Math.floor(scale * y));
  let sharp = 0;
  for (const [i, item] of ref.images.entries()) {
    const row = Math.floor(i / 3);
    const [x, y, bw, bh] = item.box;
    const w = [80, 76, 32, 80, 80, 72][row];
    const h = row === 4 ? 56 : w;
    const expectedMode = i % 3 === 0 ? (i === 0 ? 'auto' : 'pixelated') : i % 3 === 1 ? 'crisp-edges' : 'auto';
    assert.equal(item.mode, expectedMode);
    assert.equal(item.fit, row === 4 ? 'cover' : 'fill');
    assert.equal(item.position, row === 4 ? 'calc(100% - 8px) calc(100% - 8px)' : '50% 50%');
    assert.deepEqual(item.natural, row === 2 ? [48, 48] : [8, 8]);
    assert.deepEqual([x, y, bw, bh], [16 + (i % 3) * (w + 24), 16 + row * 112, w + 16, h + 16]);
    assert.ok(matches(point(x + 2, y + 2), border));
    assert.ok(matches(point(x + 6, y + 6), padding));
    const mode = i === 0 && changed ? ref.changedFirstMode : item.mode;
    const nearest = mode !== 'auto';
    if (nearest) ++sharp;
    const colors = sampleColors(row);
    const cells = row === 2 ? 16 : 8;
    const cell = w * scale / cells;
    const left = (x + 8) * scale, upper = (y + 8) * scale;
    const ox = left - (row === 4 ? 8 * scale : 0);
    const oy = upper - (row === 4 ? 32 * scale : 0);
    let count = 0, mixed = 0, solid = 0;
    for (let py = Math.floor(upper); py < upper + h * scale; ++py) {
      const v = py + 0.5 - oy;
      for (let px = Math.floor(left); px < left + w * scale; ++px) {
        const u = px + 0.5 - ox;
        const sample = pixel(px, py);
        const inside = Math.min(px + 0.5 - left, py + 0.5 - upper,
          left + w * scale - px - 0.5, upper + h * scale - py - 0.5);
        if (inside < 1) continue;
        const edge = Math.min(u, v, w * scale - u, w * scale - v);
        if (edge < -1) {
          if (!matches(sample, padding)) assert.fail(JSON.stringify({ i, px, py, sample }));
          continue;
        }
        if (edge < 1) continue;
        ++count;
        if (!nearest) {
          if (!colors.some(color => matches(sample, color))) ++mixed;
          continue;
        }
        // 두 원본 칸이 같은 거리인 경우에만 인접한 색을 허용한다.
        const eps = 1 / 256;
        const a = Math.max(0, Math.floor((u - eps) / cell));
        const b = Math.min(cells - 1, Math.floor((u + eps) / cell));
        const c = Math.max(0, Math.floor((v - eps) / cell));
        const d = Math.min(cells - 1, Math.floor((v + eps) / cell));
        if (a === b && c === d) ++solid;
        let found = false;
        for (let k = a; k <= b; ++k) {
          for (let l = c; l <= d; ++l) {
            if (matches(sample, colors[(k + l) % 4])) found = true;
          }
        }
        if (!found) assert.fail(JSON.stringify({ i, px, py, sample, a, b, c, d }));
      }
    }
    assert.ok(count > 700, String(i));
    if (nearest) {
      assert.ok(solid > count * 0.75, JSON.stringify({ i, solid, count }));
    } else {
      assert.ok(mixed > count / 10, JSON.stringify({ i, mixed, count }));
      // 자동 보간이 단색으로 대체되는 회귀도 검출한다.
      for (const k of [0, 1, 2, 3]) {
        const sx = Math.floor(ox + (k + 1.5) * cell);
        const sy = Math.floor(oy + (row === 4 ? 4.5 : 1.5) * cell);
        const base = row === 4 ? k + 5 : k + 2;
        const actual = pixel(sx, sy);
        const tolerance = Math.ceil(255 / cell) + 2;
        const expected = colors[base % 4];
        assert.ok(expected.every((value, j) => Math.abs(value - actual[j]) <= tolerance),
          JSON.stringify({ i, k, actual, expected }));
      }
    }
  }
  assert.equal(sharp, changed ? 12 : 11);
  const [x, y, w, h] = ref.bar;
  const line = runs(0, Math.floor(340 * scale), px => matches(pixel(px, Math.floor((y + 3) * scale)), border));
  assert.equal(line.length, 1);
  near(line[0][0], x * scale);
  near(line[0][1], (x + w) * scale);
  const strip = runs(Math.floor(686 * scale), Math.ceil(696 * scale),
    py => matches(pixel(Math.floor((x + 20) * scale), py), border));
  assert.equal(strip.length, 1);
  near(strip[0][0], y * scale);
  near(strip[0][1], (y + h) * scale);
}

// 동일한 배율의 Chrome 원본과 직접 대조한다. 원색을 바꾸지 않는 두 모드가 대상이다.
function compareSharp(mobile, chrome) {
  const { scale, top, image } = mobile;
  let count = 0, ties = 0;
  for (const [i, { box, fit, mode }] of ref.images.entries()) {
    if (mode === 'auto') continue;
    const [x, y, width, height] = box;
    const left = (x + 8) * scale, upper = (y + 8) * scale;
    const cells = Math.floor(i / 3) === 2 ? 16 : 8;
    const cell = (width - 16) * scale / cells;
    const offset = fit === 'cover' ? [8, 32] : [0, 0];
    for (let py = Math.ceil(upper + 1); py < (y + height - 8) * scale - 1.5; ++py) {
      for (let px = Math.ceil(left + 1); px < (x + width - 8) * scale - 1.5; ++px) {
        const u = px + 0.5 - left + offset[0] * scale;
        const v = py + 0.5 - upper + offset[1] * scale;
        if (Math.max(u, v) >= cells * cell - 1) continue;
        ++count;
        if (matches(image.getPixel(px, py + top), chrome.getPixel(px, py))) continue;
        const onEdge = n => Math.abs(n / cell - Math.round(n / cell)) < 1e-5;
        assert.ok(onEdge(u) || onEdge(v), JSON.stringify({ i, px, py }));
        ++ties;
      }
    }
  }
  assert.ok(count > 250000 && ties < count / 50, JSON.stringify({ count, ties }));
  return { count, ties };
}

function compare(before, after) {
  const { scale, top } = before;
  let changed = 0;
  for (let y = 0; y < Math.floor(694 * scale); ++y) {
    for (let x = 0; x < Math.floor(340 * scale); ++x) {
      if (matches(before.image.getPixel(x, y + top), after.image.getPixel(x, y + top))) continue;
      assert.ok(x >= 24 * scale && x < 104 * scale && y >= 24 * scale && y < 104 * scale,
        JSON.stringify({ x, y }));
      ++changed;
    }
  }
  assert.ok(changed > 0.5 * (80 * scale) ** 2);
}

// Chrome은 반투명 원본에 알파를 먼저 곱한다. 잘린 부분은 바깥 텍셀을 읽지 않는다.
function interpolate(u, v, alphaFirst) {
  const x = u / 10 - 0.5, y = v / 10 - 0.5;
  const x0 = Math.floor(x), y0 = Math.floor(y);
  const clamp = n => Math.max(0, Math.min(7, n));
  const rgb = [0, 0, 0];
  let opacity = 0;
  for (let a = 0; a < 2; ++a) {
    for (let b = 0; b < 2; ++b) {
      const i = (clamp(a + x0) + clamp(b + y0)) % 4;
      const weight = (1 - Math.abs(x0 + a - x)) * (1 - Math.abs(y0 + b - y));
      const alpha = alphaFirst === null ? 1 : [0, 128 / 255, 1, 1][i];
      opacity += weight * alpha;
      for (let j = 0; j < 3; ++j) rgb[j] += weight * palette[i][j] * (alphaFirst ? alpha : 1);
    }
  }
  return rgb.map(c => Math.round(c * (alphaFirst ? 1 : opacity) + 248 * (1 - opacity)));
}

// 저장된 초기 화면에서 자동 보간의 두 차이를 재현한다.
function compareAuto({ scale, top, image }, chrome, index) {
  const [x, y, w, h] = ref.images[index].box;
  const alpha = index === 11;
  let mismatches = 0, maximum = 0, count = 0;
  for (let j = Math.ceil((y + 8) * scale + 1); j < (y + h - 8) * scale - 1.5; ++j) {
    for (let k = Math.ceil((x + 8) * scale + 1); k < (x + w - 8) * scale - 1.5; ++k) {
      const u = (k + 0.5) / scale - x - 8, v = (j + 0.5) / scale - y - 8;
      if (!alpha && (u >= 72 - 1 / scale || v >= 48 - 1 / scale)) continue;
      const expected = alpha ? interpolate(u, v, true) : interpolate(Math.max(u + 8, 13), Math.max(v + 32, 37), null);
      const previous = alpha ? interpolate(u, v, false) : interpolate(u + 8, v + 32, null);
      const a = chrome.getPixel(k, j), b = image.getPixel(k, j + top);
      assert.ok(matches(a, expected) && matches(b, previous), JSON.stringify({ index, k, j, a, b }));
      ++count;
      if (matches(a, b)) continue;
      if (!alpha) assert.ok(u <= 5 || v <= 5);
      ++mismatches;
      maximum = Math.max(maximum, ...a.slice(0, 3).map((c, n) => Math.abs(c - b[n])));
    }
  }
  return { count, mismatches, maximum };
}

test('Chrome에서 정수·소수 확대와 축소, 반투명 및 잘림을 구분한다', () => {
  assert.equal(ref.inputSha256, sha(input));
  assert.equal(ref.updateSha256, sha(update));
  assert.match(ref.agent, /Chrome\/159\./);
  assert.deepEqual(ref.viewport, [360, 780, 1]);
  assert.deepEqual(ref.bar, [16, 688, 304, 6]);
  assert.equal(ref.images.length, 18);
  assert.equal(ref.changedFirstMode, 'pixelated');
  const screens = ['initial', 'changed'].map(state => {
    const image = decodeRgbaPng(proof('chrome-' + state + '.png'));
    assert.deepEqual([image.width, image.height, 1], ref.viewport);
    const screen = { image, scale: 1, top: 0 };
    inspect(screen, state === 'changed');
    return screen;
  });
  compare(...screens);
});

for (const platform of ['android', 'ios']) {
  test(platform + '에서 부모의 보간 방식을 변경하면 첫 그림만 달라진다', () => {
    const a = mobile(platform, 'initial'), b = mobile(platform, 'changed');
    assert.notEqual(a.bundle, b.bundle);
    const chrome = decodeRgbaPng(proof('chrome-' + a.scale + '.png'));
    assert.deepEqual([chrome.width, chrome.height], [360 * a.scale, Math.round(780 * a.scale)]);
    inspect({ image: chrome, top: 0, scale: a.scale }, false);
    const observation = compareSharp(a, chrome);
    const results = { sharp: observation, alpha: compareAuto(a, chrome, 11), cropped: compareAuto(a, chrome, 14) };
    console.log(platform, JSON.stringify(results));
    inspect(a, false);
    inspect(b, true);
    compare(a, b);
  });
}
