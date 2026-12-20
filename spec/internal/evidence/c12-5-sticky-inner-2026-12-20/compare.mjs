import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-inner.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-inner.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.equal(oracle.states.length, 27);
const last = oracle.states.at(-1);
assert.deepEqual([last.outer, last.inner], [0, 96]);
assert.deepEqual(last.frames.sticky, [34, 90, 130, 80]);
assert.deepEqual(oracle.childSize, [140, 46, 198, 148]);
assert.deepEqual(last.child, [36, 30]);
assert.deepEqual(last.frames.child, [34, 90, 144, 50]);
assert.deepEqual(last.frames.grandchild, [22, 80, 176, 86]);
assert.deepEqual(last.frames.pin, [22, 102, 128, 20]);
assert.deepEqual(last.frames.mark, [36, 110, 84, 16]);
assert.deepEqual(last.hits.slice(10, 15), ['child', 'mark', 'mark', 'pin', 'pin']);
assert.equal(new Set(oracle.points.map(String)).size, 28);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
const colors = new Set(['db3344', '3355dd', '773399', 'ffb833', '7024be', '12aa88']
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
  assert.equal(count, 130 * 80);
  console.log(`${name}에서 28개 지점과 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

assert.deepEqual(chrome.getPixel(52, 115), [18, 170, 136, 255]);
assert.deepEqual(chrome.getPixel(52, 129), [51, 85, 221, 255]);
const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
const builds = read('builds.json');
assert.equal(builds.chrome, oracle.browser);
assert.equal(hash('../../../../tests/fixtures/css/references/c12-5-sticky-inner.json'), builds.referenceSha256);
for (const name of ['chrome.png', 'android.png', 'ios.png', 'android.log', 'ios.log']) {
  assert.equal(hash(name), builds.files[name], name);
}
for (const platform of ['android', 'ios']) {
  const log = file(platform + '.log').toString();
  assert.match(log, /rejected=missing-sticky-route/);
  assert.match(log, /rejected=conflicting-scenes/);
  assert.equal(log.match(/SUMMARY status=matched/g)?.length, 9);
  const scenes = ['missing', 'conflict', 'leaf', 'descendants', 'siblings', 'bottom', 'left', 'right', 'nested', 'scroller', 'inner'];
  assert.deepEqual(Array.from(log.matchAll(/^\[([a-z]+)\]$/gm), (m) => m[1]), scenes);
  const expectedSamples = [
    ['section-at-content-edge', 'section-after'], ['sticky-grandchild', 'sticky-parent'],
    ['sticky-second', 'sticky-second-child'], ['bottom-grandchild', 'bottom-sticky'],
    ['left-grandchild', 'left-sticky'], ['right-grandchild', 'right-sticky'],
    ['nested-grandchild', 'nested-sticky'],
    ['scroller-grandchild', 'scroller-sibling'],
    ['inner-mark', 'inner-grandchild'],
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
    const summary = part.split('\n').find((line) => line.includes('SUMMARY status=matched'));
    assert.ok(summary.includes('scroll_state_revision=' + [5, 13, 16, 13, 15, 15, 22, 22, 26][i - 2] + ' '));
    assert.match(summary, /expected_samples=2 observed_samples=2 matched_samples=2/);
    assert.match(summary, /viewport=360x260 /);
    assert.match(summary, platform === 'android' ? /surface=945x683 / : /drawable=1080x780 /);
    if (platform === 'ios') assert.match(summary, /renderer=metal-drawable-before-compositor/);
    const key = platform === 'android' ? 'run_id' : 'presentation_sequence';
    const tokens = part.match(new RegExp(key + '=[^ ]+', 'g'));
    assert.equal(tokens.length, 3);
    assert.equal(new Set(tokens).size, 1);
  }
  const inner = log.split('[inner]')[1];
  assert.match(inner, /^SPINON_C125_INNER inner_matrix=passed descendant_matrix=passed$/m);
  assert.match(inner, /boxes=19 .*scroll_state_revision=26 scroll_offsets=\[0,0;0,0;0,0;0,96;36,30\]/);
  if (platform === 'android') {
    assert.ok(inner.includes('sha256=' + hash('android.png')));
    assert.match(inner, /inner-mark x_px=137 y_px=303 /);
    assert.match(inner, /inner-grandchild x_px=137 y_px=340 /);
  } else {
    assert.match(inner, /inner-mark x=157 y=346 /);
    assert.match(inner, /inner-grandchild x=157 y=388 /);
  }
  assert.match(inner, /scroll_state_revision=26 /);
  for (const sample of inner.split('\n').filter((row) => row.includes(' sample='))) {
    const actual = sample.match(/ rgba=([\d,]+) /)?.[1];
    assert.ok(actual && sample.includes(' expected=' + actual + ' '));
  }
  assert.match(inner, /sample=inner-mark .*rgba=18,170,136,255 .* exact=true/);
  assert.match(inner, /sample=inner-grandchild .*rgba=51,85,221,255 .* exact=true/);
  const { installedSha256, on, off } = builds[platform];
  assert.match(installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(installedSha256, on.sha256);
  assert.match(off.sha256, /^[0-9a-f]{64}$/);
  assert.notEqual(on.sha256, off.sha256);
  for (const marker of [
    'SPINON_C125_INNER', 'spinon_runtime_gpu_host_eval_c12_5_sticky_inner_fixture', 'spinonC125SetInner',
    'inner-mark', platform === 'android' ? 'spinon_c125_inner' : '--spinon-c125-inner',
    oracle.htmlSha256,
  ]) {
    assert.deepEqual(off.markers[marker], []);
    assert.ok(Array.isArray(on.markers[marker]) && on.markers[marker].length > 0);
  }
}
