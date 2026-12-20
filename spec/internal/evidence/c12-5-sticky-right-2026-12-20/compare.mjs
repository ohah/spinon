import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-right.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-right.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.equal(oracle.states.length, 16);
assert.deepEqual(oracle.states.at(-1).offsets, [0, 0, 140, 0]);
assert.deepEqual(oracle.states.at(-1).frames.sticky, [167, 118, 100, 28]);
assert.deepEqual(oracle.states.at(-1).hits.slice(3, 6), ['grandchild', 'sticky', 'sibling']);
assert.equal(new Set(oracle.points.map(String)).size, 15);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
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
  let differences = 0;
  for (let y = 0; y < chrome.height; y++) {
    for (let x = 0; x < chrome.width; x++) {
      const expected = chrome.getPixel(x, y);
      const actual = center(x, y);
      if (String(actual) !== String(expected)) differences++;
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      seen.add(String(actual));
      count++;
    }
  }
  assert.equal(differences, 0, name + " 전체 화면 차이");
  assert.deepEqual(seen, colors);
  assert.equal(count, 100 * 28);
  console.log(`${name}에서 15개 지점과 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

assert.deepEqual(chrome.getPixel(221, 130), [51, 85, 221, 255]);
assert.deepEqual(chrome.getPixel(245, 130), [219, 51, 68, 255]);
const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
const builds = read('builds.json');
assert.equal(builds.chrome, oracle.browser);
assert.equal(hash('../../../../tests/fixtures/css/references/c12-5-sticky-right.json'), builds.referenceSha256);
for (const name of ['chrome.png', 'android.png', 'ios.png', 'android.log', 'ios.log']) {
  assert.equal(hash(name), builds.files[name], name);
}
for (const platform of ['android', 'ios']) {
  const log = file(platform + '.log').toString();
  assert.match(log, /rejected=missing-sticky-route/);
  assert.match(log, /rejected=conflicting-scenes/);
  assert.equal(log.match(/SUMMARY status=matched/g)?.length, 6);
  const scenes = ['missing', 'conflict', 'leaf', 'descendants', 'siblings', 'bottom', 'left', 'right'];
  assert.deepEqual(Array.from(log.matchAll(/^\[([a-z]+)\]$/gm), (m) => m[1]), scenes);
  const expectedSamples = [
    ['section-at-content-edge', 'section-after'], ['sticky-grandchild', 'sticky-parent'],
    ['sticky-second', 'sticky-second-child'], ['bottom-grandchild', 'bottom-sticky'],
    ['left-grandchild', 'left-sticky'], ['right-grandchild', 'right-sticky'],
  ];
  for (const [i, name] of scenes.entries()) {
    const part = log.split('[' + name + ']')[1].split('\n[')[0];
    if (i < 2) {
      assert.ok(part.includes(i ? 'rejected=conflicting-scenes' : 'rejected=missing-sticky-route'));
      assert.doesNotMatch(part, /status=(?:passed|matched)/);
      continue;
    }
    assert.doesNotMatch(part, /status=error|rejected=|exact=false/);
    assert.equal(part.match(/STICKY_SUMMARY status=passed/g)?.length, 1);
    assert.equal(part.match(/SUMMARY status=matched/g)?.length, 1);
    assert.equal(part.match(/ exact=true/g)?.length, 2);
    const samples = Array.from(part.matchAll(/ sample=([^ ]+) /g), (m) => m[1]);
    assert.deepEqual(samples, expectedSamples[i - 2]);
    const summary = part.split('\\n').find((line) => line.includes('SUMMARY status=matched'));
    assert.ok(summary.includes('scroll_state_revision=' + [5, 13, 16, 13, 15, 15][i - 2] + ' '));
    assert.match(summary, /expected_samples=2 observed_samples=2 matched_samples=2/);
    const key = platform === 'android' ? 'run_id' : 'presentation_sequence';
    const tokens = part.match(new RegExp(key + '=[^ ]+', 'g'));
    assert.equal(tokens.length, 3);
    assert.equal(new Set(tokens).size, 1);
  }
  const right = log.split('[right]')[1];
  assert.match(right, /boxes=16 .*scroll_state_revision=15 scroll_offsets=\[0,0;0,0;0,0;140,0\]/);
  if (platform === 'android') {
    assert.ok(right.includes('sha256=' + hash('android.png')));
    assert.match(right, /right-grandchild x_px=581 y_px=342 /);
    assert.match(right, /right-sticky x_px=644 y_px=342 /);
  } else {
    assert.match(right, /right-grandchild x=664 y=391 /);
    assert.match(right, /right-sticky x=736 y=391 /);
  }
  assert.match(right, /scroll_state_revision=15 /);
  assert.match(right, /sample=right-grandchild .*rgba=51,85,221,255 .* exact=true/);
  assert.match(right, /sample=right-sticky .*rgba=219,51,68,255 .* exact=true/);
  const { installedSha256, on, off } = builds[platform];
  assert.match(installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(installedSha256, on.sha256);
  assert.match(off.sha256, /^[0-9a-f]{64}$/);
  assert.notEqual(on.sha256, off.sha256);
  for (const marker of [
    'spinon_runtime_gpu_host_eval_c12_5_sticky_right_fixture', 'spinonC125SetRight',
    'right-grandchild', platform === 'android' ? 'spinon_c125_right' : '--spinon-c125-right',
    oracle.htmlSha256,
  ]) {
    assert.deepEqual(off.markers[marker], []);
    assert.ok(Array.isArray(on.markers[marker]) && on.markers[marker].length > 0);
  }
}
