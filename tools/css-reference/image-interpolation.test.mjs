import assert from 'node:assert/strict';
import test from 'node:test';
import { samplingCapture } from './image-sampling-capture.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';

const previous = path => read('spec/internal/evidence/image-sampling/' + path);
const proof = path => read('spec/internal/evidence/alpha-interpolation/' + path);
const input = read('tests/fixtures/css/c18/image-sampling.html');
const update = read('tests/fixtures/css/c18/alpha-interpolation-update.js');
const ref = JSON.parse(read('tests/fixtures/css/references/image-sampling.json'));
const difference = (a, b) => Math.max(...a.map((v, i) => Math.abs(v - b[i])));

const dataImage = source => decodeRgbaPng(Buffer.from(source.split(',')[1], 'base64'));
const initialPng = dataImage([...input.toString().matchAll(/src="([^"]+)"/g)][11][1]);
const changedPng = dataImage(update.toString().match(/const source = "([^"]+)"/)[1]);

// 배경에 각각 합성한 네 색을 섞는다. 셰이더의 나눗셈이나 양자화 코드는 사용하지 않는다.
function reference(png, scale) {
  const [x, y, w, h] = ref.images[11].box;
  const axis = (p, start, size) => {
    const at = ((p + 0.5) / scale - start - 8) * 8 / (size - 16) - 0.5;
    const i = Math.floor(at), t = at - i;
    return [[Math.max(i, 0), 1 - t], [Math.min(7, i + 1), t]];
  };
  const values = [];
  for (let j = Math.ceil((y + 8) * scale + 1); j < (y + h - 8) * scale - 1.5; ++j) {
    for (let i = Math.ceil((x + 8) * scale + 1); i < (x + w - 8) * scale - 1.5; ++i) {
      const rgb = [0, 0, 0];
      for (const [u, a] of axis(i, x, w)) {
        for (const [v, b] of axis(j, y, h)) {
          const pixel = png.getPixel(u, v), alpha = pixel[3] / 255;
          for (let k = 0; k < 3; ++k) rgb[k] += a * b * (alpha * pixel[k] + (1 - alpha) * 248);
        }
      }
      values.push([i, j, [...rgb.map(Math.round), 255]]);
    }
  }
  return values;
}

function assess(mobile, chrome, png) {
  const { image, scale, top } = mobile;
  const samples = reference(png, scale);
  let mismatches = 0, maximum = 0, model = 0;
  for (const [x, y, expected] of samples) {
    const browser = chrome.getPixel(x, y), actual = image.getPixel(x, y + top);
    const distance = difference(browser, actual);
    if (distance > 2) ++mismatches;
    maximum = Math.max(maximum, distance);
    model = Math.max(model, difference(actual, expected));
    if (difference(browser, expected) > 2) assert.fail(JSON.stringify({ x, y, browser, expected }));
  }
  return { count: samples.length, mismatches, maximum, model };
}

test('두 PNG는 알파가 0인 16개 픽셀의 RGB에서만 다르다', () => {
  assert.equal(sha(input), ref.inputSha256);
  assert.equal(ref.images.length, 18);
  assert.deepEqual(ref.images[11].box, [224, 352, 96, 96]);
  assert.equal(ref.images[11].mode, 'auto');
  assert.deepEqual(ref.images[11].natural, [8, 8]);
  for (const image of [initialPng, changedPng]) assert.deepEqual([image.width, image.height], [8, 8]);
  let hidden = 0;
  for (let y = 0; y < 8; ++y) {
    for (let x = 0; x < 8; ++x) {
      const a = initialPng.getPixel(x, y), b = changedPng.getPixel(x, y);
      if (a[3] === 0) {
        assert.deepEqual(a, [37, 44, 81, 0]);
        assert.deepEqual(b, [255, 0, 255, 0]);
        ++hidden;
      } else {
        assert.deepEqual(a, b);
      }
    }
  }
  assert.equal(hidden, 16);
});

function checkSurroundings(before, current, edited) {
  const { scale, top } = current;
  // 시스템 표시와 대체 글꼴이 있는 줄은 제외하고, 마지막 막대까지 대조한다.
  for (let y = 0; y < Math.floor(694 * scale); ++y) {
    for (let x = 0; x < Math.floor(340 * scale); ++x) {
      const pixel = current.image.getPixel(x, y + top);
      if (difference(pixel, edited.image.getPixel(x, y + top)) !== 0) {
        assert.fail(JSON.stringify({ x, y, pixel, changed: edited.image.getPixel(x, y + top) }));
      }
      if (x >= 232 * scale && x < 312 * scale && y >= 360 * scale && y < 440 * scale) continue;
      if (difference(pixel, before.getPixel(x, y + top)) > 2) {
        assert.fail(JSON.stringify({ x, y, pixel, before: before.getPixel(x, y + top) }));
      }
    }
  }
}

for (const platform of ['android', 'ios']) {
  test(platform + '에서 반투명 PNG가 Chrome과 일치하며 숨은 색을 바꿔도 화면은 유지된다', () => {
    const current = samplingCapture(platform, 'initial', proof, update);
    const edited = samplingCapture(platform, 'changed', proof, update);
    assert.notEqual(current.bundle, edited.bundle);
    const oldBytes = previous('initial/' + platform + '.png');
    const initial = JSON.parse(previous('initial/' + platform + '.json'));
    assert.equal(sha(oldBytes), initial.captureSha256);
    assert.equal(initial.inputSha256, sha(input));
    assert.equal(initial.scale, current.scale);
    assert.deepEqual(initial.origin, [0, current.top]);
    const old = decodeRgbaPng(oldBytes);
    const chrome = decodeRgbaPng(previous('chrome-' + current.scale + '.png'));
    assert.deepEqual([chrome.width, chrome.height], [360 * current.scale, Math.round(780 * current.scale)]);
    const baseline = assess({ ...current, image: old }, chrome, initialPng);
    const corrected = assess(current, chrome, initialPng);
    const changed = assess(edited, chrome, changedPng);
    console.log(platform, JSON.stringify({ baseline, corrected, changed }));
    assert.equal(baseline.count, platform === 'android' ? 43264 : 56644);
    assert.equal(baseline.mismatches, platform === 'android' ? 38127 : 49954);
    assert.equal(baseline.maximum, 52);
    for (const result of [corrected, changed]) {
      assert.equal(result.count, baseline.count);
      assert.equal(result.mismatches, 0);
      assert.ok(result.model <= 2);
    }
    checkSurroundings(old, current, edited);
  });
}
