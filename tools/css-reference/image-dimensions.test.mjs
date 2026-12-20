import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const proof = file => read('spec/internal/evidence/image-dimensions/' + file);
const input = read('tests/fixtures/css/c14/image-dimensions.html');
const update = read('tests/fixtures/css/c14/image-dimensions-update.js');
const script = read('examples/bootstrap/root-app.js');
const reference = JSON.parse(read('tests/fixtures/css/references/image-dimensions.json'));
const border = [36, 72, 120];
const palette = [
  [255, 255, 64],
  [0, 255, 64],
  [255, 0, 64],
  [0, 0, 64],
];
const matches = (pixel, expected) => expected.every((c, i) => Math.abs(pixel[i] - c) <= 2);

function capture(platform, state) {
  if (platform === 'chrome') {
    const image = decodeRgbaPng(proof('chrome-' + state + '.png'));
    assert.deepEqual([image.width, image.height, 1], reference.viewport);
    return { image, scale: 1, origin: [0, 0] };
  }
  const android = platform === 'android';
  const evidence = state + '/' + platform;
  const report = JSON.parse(proof(evidence + '.json'));
  const bytes = proof(evidence + '.png');
  assert.equal(sha(bytes), report.captureSha256);
  assert.equal(sha(input), report.inputSha256);
  const changed = state === 'changed';
  assert.equal(
    sha(changed ? Buffer.concat([script, Buffer.from('\n'), update]) : script),
    report.sourceSha256,
  );
  for (const field of ['installedSha256', 'bundleSha256']) assert.match(report[field], /^[a-f0-9]{64}$/);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=30 /);
  assert.match(
    report.draw,
    /status=0 presented boxes=30 .*runtime_image_count=18 image_draw_count=18 runtime_text_count=1 glyph_batch_draw_count=1\b/,
  );
  const token = name => report.boot.split(' ').find(t => t.startsWith(name + '='));
  for (const name of ['generation', 'document_revision', 'environment_revision']) {
    const value = token(name);
    assert.ok(value && report.draw.split(' ').includes(value), name);
  }
  assert.equal(token('document_revision'), 'document_revision=' + (changed ? 5 : 2));
  assert.ok(report.draw.split(' ').includes('render_tree_revision=' + (changed ? 5 : 2)));
  const { scale, origin } = report;
  assert.equal(scale, android ? 2.625 : 3);
  assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
  const image = decodeRgbaPng(bytes);
  assert.deepEqual(report.screen, [image.width, image.height]);
  assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
  return { image, scale, origin, report };
}

// 네 색 모두 파란 채널이 64다. 배경·테두리·패딩과 구분해 실제 그림의 네 변을 찾는다.
function inspect({ image, scale, origin }, state) {
  const [ox, oy] = origin;
  const x = v => ox + Math.floor(v * scale);
  const y = v => oy + Math.floor(v * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const pixel = (a, b) => rgb(x(a), y(b));
  const axis = (from, to, present, expected, extent) => {
    const bands = runs(from, to, present);
    assert.equal(bands.length, 1, JSON.stringify({ bands, expected }));
    near(bands[0][0], expected);
    near(bands[0][1], expected + extent * scale);
    return bands[0];
  };
  const frames = reference[state];
  const result = [];
  for (const { i, natural } of reference.images) {
    assert.deepEqual(natural, [24, 16]);
    const [left, top, w, h] = frames[i];
    if (!w || !h || i === 16) continue;
    const inset = i === 21 || i === 22 ? 8 : 0;
    const l = left + inset,
      t = top + inset,
      width = w - inset * 2,
      height = h - inset * 2;
    const inside = c => Math.abs(c[2] - 64) <= 2;
    const row = y(t + height / 4),
      col = x(l + width / 4);
    const horizontal = axis(
      x(left - 3),
      x(left + w + 3),
      px => inside(rgb(px, row)),
      ox + l * scale,
      width,
    );
    const vertical = axis(y(top - 3), y(top + h + 3), py => inside(rgb(col, py)), oy + t * scale, height);
    if (inset) {
      assert.ok(matches(pixel(left + 2, top + 2), border));
      assert.ok(matches(pixel(left + 6, top + 6), [255, 227, 180]));
    }
    for (const [j, color] of palette.entries()) {
      const p = pixel(l + width * (j % 2 ? 0.75 : 0.25), t + height * (j < 2 ? 0.25 : 0.75));
      assert.ok(matches(p, color), JSON.stringify({ i, j, p, color }));
    }
    result.push({ horizontal, vertical });
  }
  assert.equal(result.length, 18);
  // 넷째 행의 앞쪽 세 이미지는 크기가 0이거나 숨겨져 있다.
  const [start, top, , height] = frames[13];
  const last = frames[17][0];
  for (let py = y(top + 1); py < y(top + height - 1); py++)
    for (let px = x(start + 1); px < x(last - 1); px++) assert.ok(matches(rgb(px, py), [255, 255, 255]));
  const [l, t, w, h] = frames.at(-1);
  const after = axis(y(400), y(490), py => matches(rgb(x(290), py), border), oy + t * scale, h);
  axis(x(0), x(340), px => matches(rgb(px, y(t + 3)), border), ox + l * scale, w);
  return { result, after };
}

test('공통 HTML과 Chrome의 입력·크기·후속 배치를 확인한다', () => {
  assert.equal(reference.inputSha256, sha(input));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.equal(reference.images.length, 21);
  for (const state of ['initial', 'changed']) {
    assert.equal(reference[state].length, 30);
    inspect(capture('chrome', state), state);
  }
  assert.deepEqual(reference.initial[1], [16, 16, 72, 48]);
  assert.deepEqual(reference.changed[1], [16, 16, 108, 72]);
  for (let i = 4; i < 30; i++) {
    const [x, y, w, h] = reference.initial[i];
    assert.deepEqual(reference.changed[i], [x, y + 24, w, h]);
  }
});

for (const platform of ['android', 'ios']) {
  for (const state of ['initial', 'changed']) {
    test(platform + ' ' + state + '의 네 변과 그림 색을 Chrome 배치와 비교한다', () => {
      inspect(capture(platform, state), state);
    });
  }
  test(platform + '에서 V8 속성 변경 후 뒤따르는 그림과 막대가 24px 이동한다', () => {
    const first = capture(platform, 'initial');
    const changed = capture(platform, 'changed');
    assert.notEqual(first.report.bundleSha256, changed.report.bundleSha256);
    const a = inspect(first, 'initial');
    const b = inspect(changed, 'changed');
    near(b.after[0] - a.after[0], 24 * first.scale);
    for (const [i, bounds] of a.result.entries()) {
      near(b.result[i].vertical[0] - bounds.vertical[0], (i < 3 ? 0 : 24) * first.scale);
      if (i >= 3) assert.deepEqual(bounds.horizontal, b.result[i].horizontal);
    }
  });
}
