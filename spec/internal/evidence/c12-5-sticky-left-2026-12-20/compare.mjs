import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-left.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-left.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.deepEqual(oracle.states.map(({ offsets }) => offsets), [
  [0, 0, 0, 0], [0, 0, 51, 0], [0, 0, 52, 0], [0, 0, 53, 0],
  [0, 0, 112, 0], [16, 0, 112, 0], [0, 10, 112, 12], [16, 10, 112, 12],
  [0, 0, 225, 0], [0, 0, 226, 0], [0, 0, 227, 0], [0, 0, 258, 0],
  [0, 0, 352, 0], [0, 0, 52, 0], [0, 0, 0, 0], [0, 0, 112, 0],
]);
assert.deepEqual(oracle.states[0], oracle.states[14]);
assert.deepEqual(oracle.states[2], oracle.states[13]);
assert.deepEqual(oracle.states[4], oracle.states[15]);
assert.equal(oracle.points.length, 15);
assert.equal(new Set(oracle.points.map(String)).size, 15);
for (const { frames, hits, offsets: [a, b, s, t] } of oracle.states) {
  assert.equal(hits.length, oracle.points.length);
  assert.equal(Object.keys(frames).length, 7);
  const x = Math.min(Math.max(94 - s, 42), 268 - s) - a;
  const y = 118 - t - b;
  assert.deepEqual(frames.sticky, [x, y, 100, 28]);
  assert.deepEqual(frames.grandchild, [x + 42, y + 4, 50, 22]);
}
assert.deepEqual(oracle.states.at(-1).hits.slice(3, 6), ['grandchild', 'sticky', 'sibling']);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
const black = decodeRgbaPng(file('chrome-black.png'));
assert.deepEqual([black.width, black.height], [360, 260]);
const colors = new Set(['db3344', '249b75', '3355dd', 'ffb833']
  .map((hex) => String([...Buffer.from(hex, 'hex'), 255])));
function compare(name, image, left, top, width, height) {
  function center(x, y) {
    return image.getPixel(
      left + Math.floor((x + 0.5) * width / chrome.width),
      top + Math.floor((y + 0.5) * height / chrome.height),
    );
  }
  for (const [x, y] of oracle.points) {
    assert.deepEqual(center(x, y), chrome.getPixel(x, y), `${name} 지점 (${x}, ${y})`);
  }
  const seen = new Set();
  let count = 0;
  let background = 0;
  for (let y = 0; y < chrome.height; y++) {
    for (let x = 0; x < chrome.width; x++) {
      const expected = chrome.getPixel(x, y);
      const actual = center(x, y);
      const control = black.getPixel(x, y);
      assert.deepEqual(actual, control, `${name} 배경 대조 (${x}, ${y})`);
      if (String(expected) !== String(control)) {
        assert.deepEqual(expected, [255, 255, 255, 255]);
        assert.deepEqual(control, [0, 0, 0, 255]);
        background++;
      }
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      seen.add(String(actual));
      count++;
    }
  }
  assert.equal(background, 34388);
  assert.deepEqual(seen, colors);
  assert.equal(count, 100 * 28);
  console.log(`${name}에서 15개 지점과 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

assert.deepEqual(chrome.getPixel(96, 130), [51, 85, 221, 255]);
assert.deepEqual(chrome.getPixel(120, 130), [219, 51, 68, 255]);
const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
const builds = read('builds.json');
for (const name of ['chrome.png', 'chrome-black.png', 'android.png', 'ios.png', 'android.log', 'ios.log']) {
  assert.equal(hash(name), builds.files[name], name);
}
for (const platform of ['android', 'ios']) {
  const log = file(platform + '.log').toString();
  assert.match(log, /rejected=missing-sticky-route/);
  assert.match(log, /rejected=conflicting-scenes/);
  assert.equal(log.match(/SUMMARY status=matched/g)?.length, 5);
  const scenes = ['missing', 'conflict', 'leaf', 'descendants', 'siblings', 'bottom', 'left'];
  assert.deepEqual(Array.from(log.matchAll(/^\[([a-z]+)\]$/gm), (m) => m[1]), scenes);
  for (const [i, name] of scenes.entries()) {
    const part = log.split('[' + name + ']')[1].split('\n[')[0];
    if (i < 2) {
      assert.ok(part.includes(i ? 'rejected=conflicting-scenes' : 'rejected=missing-sticky-route'));
      assert.doesNotMatch(part, /status=(?:passed|matched)/);
      continue;
    }
    assert.equal(part.match(/STICKY_SUMMARY status=passed/g)?.length, 1);
    assert.equal(part.match(/SUMMARY status=matched/g)?.length, 1);
    assert.equal(part.match(/ exact=true/g)?.length, 2);
    assert.ok(part.includes('scroll_state_revision=' + [5, 13, 16, 13, 15][i - 2] + ' '));
  }
  const left = log.split('[left]')[1];
  assert.match(left, /boxes=16 .*scroll_state_revision=15 scroll_offsets=\[0,0;0,0;0,0;112,0\]/);
  if (platform === 'android') {
    assert.ok(left.includes('sha256=' + hash('android.png')));
    assert.match(left, /left-grandchild x_px=253 y_px=342 /);
    assert.match(left, /left-sticky x_px=316 y_px=342 /);
  } else {
    assert.match(left, /left-grandchild x=289 y=391 /);
    assert.match(left, /left-sticky x=361 y=391 /);
  }
  assert.match(left, /scroll_state_revision=15 /);
  assert.match(left, /sample=left-grandchild .*rgba=51,85,221,255 .* exact=true/);
  assert.match(left, /sample=left-sticky .*rgba=219,51,68,255 .* exact=true/);
  const { installedSha256, on, off } = builds[platform];
  assert.match(installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(installedSha256, on.sha256);
  assert.match(off.sha256, /^[0-9a-f]{64}$/);
  assert.notEqual(on.sha256, off.sha256);
  for (const marker of [
    'spinon_runtime_gpu_host_eval_c12_5_sticky_left_fixture', 'spinonC125SetLeft',
    'left-grandchild', platform === 'android' ? 'spinon_c125_left' : '--spinon-c125-left',
    oracle.htmlSha256,
  ]) {
    assert.deepEqual(off.markers[marker], []);
    assert.ok(on.markers[marker].length > 0);
  }
}
