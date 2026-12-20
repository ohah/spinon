import assert from 'node:assert/strict';
import test from 'node:test';
import { samplingCapture } from './image-sampling-capture.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';

const previous = path => read('spec/internal/evidence/alpha-interpolation/' + path);
const proof = path => read('spec/internal/evidence/image-crop/' + path);
const input = read('tests/fixtures/css/c18/image-sampling.html');
const update = read('tests/fixtures/css/c18/image-crop-update.js');
const ref = JSON.parse(read('tests/fixtures/css/references/image-sampling.json'));
const chrome = JSON.parse(proof('chrome.json'));
const diff = (a, b) => Math.max(...a.map((v, i) => Math.abs(v - b[i])));
const source = [...input.toString().matchAll(/src="([^"]+)"/g)][14][1];
const png = decodeRgbaPng(Buffer.from(source.split(',')[1], 'base64'));

// 8×8 원본을 80×80으로 확대했다. 그림 원점부터 잰 거리를 원본 픽셀 중심에 맞춘다.
function color(u, v) {
  const axis = p => {
    const t = Math.max(0, Math.min(7, p / 10 - 0.5));
    return [[Math.floor(t), 1 - t % 1], [Math.ceil(t), t % 1]];
  };
  const rgba = [0, 0, 0, 0];
  for (const [x, a] of axis(u)) {
    for (const [y, b] of axis(v)) {
      const pixel = png.getPixel(x, y);
      for (let i = 0; i < 4; ++i) rgba[i] += pixel[i] * a * b;
    }
  }
  return rgba.map(Math.round);
}

function expected(u, v, moved) {
  if (moved) {
    if (u < 8 || v < 8) return [248, 248, 248, 255];
    return color(Math.min(u - 8, 67), Math.min(v - 8, 43));
  }
  if (u >= 72 || v >= 48) return [248, 248, 248, 255];
  return color(Math.max(u + 8, 13), Math.max(v + 32, 37));
}

function assess(platform, state, mobile) {
  const { scale, image, top } = mobile;
  const moved = state === 'changed';
  const record = chrome[scale];
  const bytes = proof(state + '-' + scale + '.png');
  assert.equal(sha(bytes), record[state]);
  assert.deepEqual(record.computed, [ref.agent, scale, 224, 464, 96, 72, 'auto', 'cover', '8px 8px', 8, 8]);
  const browser = decodeRgbaPng(bytes);
  assert.deepEqual([browser.width, browser.height], [360 * scale, Math.round(780 * scale)]);
  let count = 0, maximum = 0, mismatches = 0, model = 0, interior = 0, failures = 0, worst = 0;
  for (let y = 472 * scale; y < 528 * scale; ++y) {
    for (let x = 232 * scale; x < 312 * scale; ++x) {
      const u = (x + 0.5) / scale - 232, v = (y + 0.5) / scale - 472;
      const reference = browser.getPixel(x, y);
      const pixel = image.getPixel(x, y + top);
      const distance = diff(reference, pixel);
      const error = diff(expected(u, v, moved), reference);
      model = Math.max(model, error);
      ++count;
      if (distance > 2) ++mismatches;
      maximum = Math.max(maximum, distance);
      // C18.7에서 비교한 구간과 반대편의 대칭 구간을 별도 집계한다.
      const a = moved ? 80 - u : u, b = moved ? 56 - v : v;
      if (a < 1 / scale || b < 1 / scale || a >= 72 - 1 / scale || b >= 48 - 1 / scale) continue;
      ++interior;
      if (distance > 2) ++failures;
      worst = Math.max(worst, distance);
    }
  }
  console.log(platform, state, JSON.stringify({ count, mismatches, maximum, model, interior, failures, worst }));
  assert.ok(model <= 2);
  return { count, mismatches, maximum, interior, failures, worst };
}

test('잘린 원본의 폭이 한 칸보다 좁을 때와 부모가 가릴 때를 구분한다', () => {
  const control = read('tests/fixtures/css/c18/image-crop-controls.html');
  assert.equal(sha(control), chrome.controls.input);
  const bytes = proof('controls.png');
  assert.equal(sha(bytes), chrome.controls.capture);
  const screen = decodeRgbaPng(bytes);
  assert.deepEqual([screen.width, screen.height], [160, 120]);
  assert.deepEqual([...control.toString().matchAll(/src="([^"]+)"/g)].map(m => m[1]), [source, source]);
  // 세로 구간 19~23의 끝에서 원본 반 칸을 빼면 18이다. 중점 21과 다른 색이다.
  assert.ok(diff(color(0.5, 18), color(0.5, 21)) > 20);
  for (let y = 0; y < 120; ++y) {
    for (let x = 0; x < 160; ++x) {
      let target = [255, 255, 255, 255];
      if (x < 80 && y < 4) target = color(x + 0.5, 18);
      if (x < 68 && y >= 20 && y < 72) target = color(x + 8.5, y - 7.5);
      assert.ok(diff(screen.getPixel(x, y), target) <= 2, `위치 ${x}, ${y}`);
    }
  }
});

test('다섯째 줄 오른쪽의 PNG 위치만 반대로 옮긴다', () => {
  assert.equal(sha(input), ref.inputSha256);
  assert.equal(sha(update), chrome.update);
  assert.deepEqual(ref.images[14], {
    box: [224, 464, 96, 72], fit: 'cover', mode: 'auto', natural: [8, 8],
    position: 'calc(100% - 8px) calc(100% - 8px)',
  });
  assert.deepEqual([png.width, png.height], [8, 8]);
  assert.equal(chrome.viewport.join(','), '360,780');
  for (let y = 0; y < 8; ++y) {
    for (let x = 0; x < 8; ++x) assert.equal(png.getPixel(x, y)[3], 255);
  }
});

function surroundings(previousImage, initial, changed) {
  const { scale, top } = initial;
  for (let y = 0; y < Math.floor(694 * scale); ++y) {
    for (let x = 0; x < Math.floor(340 * scale); ++x) {
      if (x >= 232 * scale && x < 312 * scale && y >= 472 * scale && y < 528 * scale) continue;
      const pixel = initial.image.getPixel(x, y + top);
      if (diff(pixel, previousImage.getPixel(x, y + top)) > 2 ||
          diff(pixel, changed.image.getPixel(x, y + top)) !== 0) {
        assert.fail(JSON.stringify({ x, y, pixel, before: previousImage.getPixel(x, y + top),
          moved: changed.image.getPixel(x, y + top) }));
      }
    }
  }
}

for (const platform of ['android', 'ios']) {
  test(platform + '에서 자동 보간은 양쪽 잘림을 따르고 주변은 바뀌지 않는다', () => {
    const initial = samplingCapture(platform, 'initial', proof, update);
    const changed = samplingCapture(platform, 'changed', proof, update);
    assert.notEqual(initial.bundle, changed.bundle);
    const old = samplingCapture(platform, 'initial', previous, update);
    const before = assess(platform, 'initial', old);
    assert.deepEqual(before, platform === 'android'
      ? { count: 30870, mismatches: 3797, maximum: 106, interior: 23188, failures: 3459, worst: 97 }
      : { count: 40320, mismatches: 4940, maximum: 104, interior: 30388, failures: 4553, worst: 97 });
    for (const [state, sample] of [['initial', initial], ['changed', changed]]) {
      const after = assess(platform, state, sample);
      assert.equal(after.count, before.count);
      assert.equal(after.interior, before.interior);
      assert.equal(after.mismatches, 0);
    }
    surroundings(old.image, initial, changed);
  });
}
