import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const proof = file => read('spec/internal/evidence/grid-image-percent/' + file);
const input = read('tests/fixtures/css/c14/grid-image-percent.html');
const update = read('tests/fixtures/css/c14/grid-image-percent-update.js');
const replace = read('tests/fixtures/css/c14/inline-png-replace.js');
const cached = file => read('spec/internal/evidence/inline-png-cache/' + file);
const replaced = JSON.parse(cached('chrome-replaced.json'));
const green = [32, 220, 80];
const script = read('examples/bootstrap/root-app.js');
const reference = JSON.parse(read('tests/fixtures/css/references/grid-image-percent.json'));
const border = [36, 72, 120];
const palette = [
  [255, 255, 64],
  [0, 255, 64],
  [255, 0, 64],
  [0, 0, 64],
];
const matches = (pixel, expected) => expected.every((c, i) => Math.abs(pixel[i] - c) <= 2);

function capture(platform, state, load = proof) {
  if (platform === 'chrome') {
    const image = decodeRgbaPng(load('chrome-' + state + '.png'));
    assert.deepEqual([image.width, image.height, 1], reference.viewport);
    return { image, scale: 1, origin: [0, 0] };
  }
  const android = platform === 'android';
  const evidence = state + '/' + platform;
  const report = JSON.parse(load(evidence + '.json'));
  const bytes = load(evidence + '.png');
  assert.equal(sha(bytes), report.captureSha256);
  assert.equal(sha(input), report.inputSha256);
  const mutation = { initial: null, changed: update, replaced: replace }[state];
  const revision = { initial: 2, changed: 4, replaced: 3 }[state];
  assert.equal(
    sha(mutation ? Buffer.concat([script, Buffer.from('\n'), mutation]) : script),
    report.sourceSha256,
  );
  for (const field of ['installedSha256', 'bundleSha256']) assert.match(report[field], /^[a-f0-9]{64}$/);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=36 /);
  assert.match(
    report.draw,
    /status=0 presented boxes=36 .*runtime_image_count=18 image_draw_count=18 runtime_text_count=1 glyph_batch_draw_count=1\b/,
  );
  const token = name => report.boot.split(' ').find(t => t.startsWith(name + '='));
  for (const name of ['generation', 'document_revision', 'environment_revision']) {
    const value = token(name);
    assert.ok(value && report.draw.split(' ').includes(value), name);
  }
  assert.equal(token('document_revision'), 'document_revision=' + revision);
  assert.ok(report.draw.split(' ').includes('render_tree_revision=' + revision));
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
  const frames = state === 'replaced' ? replaced.frames : reference[state];
  const result = [];
  for (const { i, natural } of reference.images) {
    assert.deepEqual(natural, [24, 16]);
    const [left, top, w, h] = frames[i];
    if (!w || !h) continue;
    const inset = i >= 22 && i <= 24 ? 8 : 0;
    const l = left + inset,
      t = top + inset,
      width = w - inset * 2,
      height = h - inset * 2;
    const swapped = state === 'replaced' && i === 2;
    const inside = c => swapped ? matches(c, green) : Math.abs(c[2] - 64) <= 2;
    if (swapped) assert.ok(matches(pixel(left + 30, top + 35), [207, 222, 240]));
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
      assert.ok(matches(p, swapped ? green : color), JSON.stringify({ i, j, p, color }));
    }
    result.push({ horizontal, vertical });
  }
  assert.equal(result.length, 18);
  // 마지막 행의 두 이미지는 한쪽 크기가 0이므로 Grid 배경이 그대로 보인다.
  const [start, top, , height] = frames[30];
  const last = frames[33][0];
  for (let py = y(top + 1); py < y(top + height - 1); py++)
    for (let px = x(start + 1); px < x(last - 1); px++) assert.ok(matches(rgb(px, py), [207, 222, 240]));
  const [l, t, w, h] = frames.at(-1);
  const after = axis(y(625), y(690), py => matches(rgb(x(290), py), border), oy + t * scale, h);
  axis(x(0), x(340), px => matches(rgb(px, y(t + 3)), border), ox + l * scale, w);
  return { result, after };
}

test('공통 HTML과 Chrome의 입력·크기·후속 배치를 확인한다', () => {
  assert.equal(reference.inputSha256, sha(input));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual(reference.viewport, [360, 780, 1]);
  assert.equal(reference.images.length, 20);
  for (const state of ['initial', 'changed']) {
    assert.equal(reference[state].length, 35);
    inspect(capture('chrome', state), state);
  }
  assert.deepEqual(reference.initial[2], [16, 16, 60, 40]);
  assert.deepEqual(reference.changed[2], [16, 16, 108, 72]);
  assert.deepEqual(reference.initial.slice(5), reference.changed.slice(5));
});

test('Chrome에서 주소 하나만 바꾸면 첫 그림의 비율만 바뀐다', () => {
  assert.equal(replaced.inputSha256, sha(input));
  assert.equal(replaced.updateSha256, sha(replace));
  assert.match(replaced.agent, /Chrome\/159\./);
  assert.deepEqual(replaced.viewport, reference.viewport);
  assert.deepEqual(replaced.frames, reference.initial.with(2, [16, 16, 60, 30]));
  assert.deepEqual(replaced.natural, reference.images.map(({ natural }) => natural).with(0, [4, 2]));
  inspect(capture('chrome', 'replaced', cached), 'replaced');
});

// 상태 표시줄과 글꼴을 제외하고 마지막 막대까지 비교한다.
function comparePixels(before, after, excludeFirst = false) {
  const y = after.origin[1];
  const width = Math.floor(340 * after.scale);
  const height = Math.floor(668 * after.scale);
  const [left, top, w, h] = reference.initial[2];
  for (let dy = 0; dy < height; dy++) {
    for (let x = 0; x < width; x++) {
      if (excludeFirst && x >= Math.floor(left * after.scale)
          && x < Math.ceil((left + w) * after.scale) && dy >= Math.floor(top * after.scale)
          && dy < Math.ceil((top + h) * after.scale)) continue;
      const old = before.image.getPixel(x, y + dy);
      const current = after.image.getPixel(x, y + dy);
      if (!matches(current, old)) assert.fail(JSON.stringify({ x, dy, old, current }));
    }
  }
}

for (const platform of ['android', 'ios']) {
  for (const state of ['initial', 'changed']) {
    test(platform + ' ' + state + '의 네 변과 그림 색을 Chrome 배치와 비교한다', () => {
      inspect(capture(platform, state), state);
    });

    test(platform + ' ' + state + '에서 PNG 공유 전후의 배치와 색이 같다', () => {
      const before = capture(platform, state);
      const after = capture(platform, state, cached);
      assert.notEqual(before.report.installedSha256, after.report.installedSha256);
      assert.equal(before.report.bundleSha256, after.report.bundleSha256);
      assert.deepEqual(inspect(after, state), inspect(before, state));
      comparePixels(before, after);
    });
  }
  test(platform + '에서 V8으로 첫 원본을 바꿔도 나머지 이미지는 바뀌지 않는다', () => {
    const before = capture(platform, 'initial', cached);
    const after = capture(platform, 'replaced', cached);
    assert.notEqual(before.report.bundleSha256, after.report.bundleSha256);
    inspect(after, 'replaced');
    comparePixels(before, after, true);
  });
  test(platform + '에서 V8으로 열과 이미지 너비를 바꾸면 첫 행에만 반영된다', () => {
    const first = capture(platform, 'initial');
    const changed = capture(platform, 'changed');
    assert.notEqual(first.report.bundleSha256, changed.report.bundleSha256);
    const a = inspect(first, 'initial');
    const b = inspect(changed, 'changed');
    assert.deepEqual(a.after, b.after);
    assert.deepEqual(a.result.slice(3), b.result.slice(3));
    near(b.result[0].horizontal[1] - a.result[0].horizontal[1], 48 * first.scale);
    near(b.result[0].vertical[1] - a.result[0].vertical[1], 32 * first.scale);
    near(b.result[1].horizontal[0] - a.result[1].horizontal[0], 24 * first.scale);
    near(b.result[2].horizontal[1] - a.result[2].horizontal[1], 6 * first.scale);
  });
}
