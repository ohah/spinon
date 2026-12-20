import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const proof = path => read('spec/internal/evidence/image-position/' + path);
const input = read('tests/fixtures/css/c18/image-position.html');
const update = read('tests/fixtures/css/c18/image-position-update.js');
const script = read('examples/bootstrap/root-app.js');
const ref = JSON.parse(read('tests/fixtures/css/references/image-position.json'));
const border = [36, 72, 120];
const padding = [255, 227, 180];
const palette = [[255, 255, 64], [0, 255, 64], [255, 0, 64], [0, 0, 64]];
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
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=32 /);
  assert.match(report.draw, /status=0 presented boxes=32 .*runtime_image_count=21 image_draw_count=20 runtime_text_count=1 glyph_batch_draw_count=1\b/);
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

function inspect({ image, scale, top }, changed) {
  const x = n => Math.floor(scale * n);
  const y = n => top + x(n);
  const pixel = (a, b) => image.getPixel(x(a), y(b));
  const axis = (bands, start, end) => {
    assert.equal(bands.length, 1, JSON.stringify({ bands, start, end }));
    near(bands[0][0], start);
    near(bands[0][1], end);
  };
  const isImage = (i, j) => Math.abs(image.getPixel(i, j)[2] - 64) <= 2;
  let visible = 0;
  for (const [i, entry] of ref.images.entries()) {
    const [l, t, w, h] = entry.content;
    assert.deepEqual(entry.natural, [24, 16]);
    assert.deepEqual(entry.box, [l - 8, t - 8, w + 16, h + 16]);
    assert.ok(matches(pixel(l - 6, t - 6), border));
    assert.ok(matches(pixel(l - 2, t - 2), padding));
    const [dx, dy, ow, oh] = changed && i === 0 ? ref.changedObjectOffsetAndSize : entry.expectedObjectOffsetAndSize;
    const left = l + Math.max(0, dx), right = l + Math.min(w, dx + ow);
    const start = t + Math.max(0, dy), end = t + Math.min(h, dy + oh);
    // 테두리 안쪽을 전부 확인한다. 그림이 상자 밖으로 벗어난 경우에는 배경만 남는다.
    for (let py = y(t - 2); py < y(t + h + 2); ++py) {
      for (let px = x(l - 2); px < x(l + w + 2); ++px) {
        const cx = px + 0.5, cy = py + 0.5 - top;
        const dist = Math.min(cx - left * scale, right * scale - cx, cy - start * scale, end * scale - cy);
        if (dist > 1) assert.ok(isImage(px, py), JSON.stringify({ i, px, py }));
        if (dist < -1) assert.ok(matches(image.getPixel(px, py), padding), JSON.stringify({ i, px, py }));
      }
    }
    if (right <= left || end <= start) continue;
    ++visible;
    const midX = x((left + right) / 2), midY = y((start + end) / 2);
    axis(runs(x(l - 3), x(l + w + 3), px => isImage(px, midY)), left * scale, right * scale);
    axis(runs(y(t - 3), y(t + h + 3), py => isImage(midX, py)), top + start * scale, top + end * scale);
    // 원본의 색 경계를 기준으로 내부 표본을 고른다.
    const seamX = l + dx + ow / 2, seamY = t + dy + oh / 2;
    let checked = 0;
    for (let quadrant = 0; quadrant < 4; quadrant++) {
      const east = quadrant % 2, south = quadrant >= 2;
      const a = east ? Math.max(left, seamX + ow / 24) : left;
      const b = east ? right : Math.min(right, seamX - ow / 24);
      const c = south ? Math.max(start, seamY + oh / 16) : start;
      const d = south ? end : Math.min(end, seamY - oh / 16);
      if (b - a < 2 || d - c < 2) continue;
      const sample = pixel((a + b) / 2, (c + d) / 2);
      assert.ok(matches(sample, palette[quadrant]), JSON.stringify({ i, quadrant, sample }));
      ++checked;
    }
    assert.ok(checked > 0, String(i));
  }
  assert.equal(visible, 20);
  const [l, t, w, h] = ref.bar;
  axis(runs(x(0), x(340), px => matches(image.getPixel(px, y(t + 3)), border)), l * scale, (l + w) * scale);
  axis(runs(y(708), y(725), py => matches(image.getPixel(x(250), py), border)), top + t * scale, top + (t + h) * scale);
}

function compare(before, after) {
  const [l, t, w, h] = ref.images[0].content;
  const { top, scale } = before;
  for (let y = 0; y < Math.floor(722 * scale); ++y) {
    for (let x = 0; x < Math.floor(340 * scale); ++x) {
      if (x >= Math.floor(l * scale) && x < Math.ceil((l + w) * scale) &&
          y >= Math.floor(t * scale) && y < Math.ceil((t + h) * scale)) continue;
      if (!matches(before.image.getPixel(x, y + top), after.image.getPixel(x, y + top))) {
        assert.fail(JSON.stringify({ x, y }));
      }
    }
  }
}

test('Chrome의 테두리·내용·그림 위치와 첫 그림 변경을 대조한다', () => {
  assert.equal(ref.inputSha256, sha(input));
  assert.equal(ref.updateSha256, sha(update));
  assert.match(ref.agent, /Chrome\/159\./);
  assert.deepEqual(ref.viewport, [360, 780, 1]);
  assert.deepEqual(ref.bar, [16, 716, 304, 6]);
  assert.equal(ref.images.length, 21);
  assert.equal(ref.images[0].position, 'calc(100% - 12px) calc(100% - 8px)');
  assert.equal(ref.changedPosition, 'calc(25% - 6px) 0%');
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
  test(platform + '에서 V8으로 위치를 바꾸어도 첫 콘텐츠 상자 밖은 같다', () => {
    const a = mobile(platform, 'initial'), b = mobile(platform, 'changed');
    assert.notEqual(a.bundle, b.bundle);
    inspect(a, false);
    inspect(b, true);
    compare(a, b);
  });
}
