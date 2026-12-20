import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-negative.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-negative.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.equal(oracle.states.length, 27);
const last = oracle.states.at(-1);
assert.deepEqual(last.offsets, [0, 0, 312, 192]);
assert.deepEqual(oracle.innerSize, [256, 144, 612, 566]);
assert.deepEqual(last.frames.sticky, [-30, 70, 100, 28]);
assert.deepEqual(last.frames.grandchild, [12, 74, 50, 22]);
assert.deepEqual(last.hits.slice(0, 8), ['inner', 'inner', 'grandchild', 'grandchild', 'grandchild', 'sticky', 'sticky', 'sibling']);
assert.equal(new Set(oracle.points.map(String)).size, 32);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
const colors = new Set(['db3344', '3355dd', 'ffb833']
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
      const visible = x >= 28 && x < 70 && y >= 76 && y < 98;
      if (visible) {
        const blue = x < 42 && y < 90;
        const orange = x < 58 && y >= 90;
        const rgba = blue ? [51, 85, 221, 255] : orange ? [255, 184, 51, 255] : [219, 51, 68, 255];
        assert.deepEqual(actual, rgba, name + ' 잘림 안쪽 (' + x + ', ' + y + ')');
      }
      assert.equal(colors.has(String(expected)), visible);
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      seen.add(String(actual));
      count++;
    }
  }
  assert.equal(differences, 0, name + " 전체 화면 차이");
  assert.deepEqual(seen, colors);
  // 왼쪽 58px와 위쪽 6px이 스크롤 영역 밖에 있고 초록 자식은 손자에 가려진다.
  assert.equal(count, 42 * 22);
  console.log(`${name}에서 전체 93,600개 중심과 32개 지점, 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

assert.deepEqual(chrome.getPixel(32, 82), [51, 85, 221, 255]);
assert.deepEqual(chrome.getPixel(50, 85), [219, 51, 68, 255]);
const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
const builds = read('builds.json');
assert.equal(builds.chrome, oracle.browser);
assert.equal(hash('../../../../tests/fixtures/css/references/c12-5-sticky-negative.json'), builds.referenceSha256);
for (const name of ['chrome.png', 'android.png', 'ios.png', 'android.log', 'ios.log']) {
  assert.equal(hash(name), builds.files[name], name);
}
for (const platform of ['android', 'ios']) {
  const log = file(platform + '.log').toString();
  assert.match(log, /rejected=missing-sticky-route/);
  assert.match(log, /rejected=conflicting-scenes/);
  assert.equal(log.match(/SUMMARY status=matched/g)?.length, 12);
  const scenes = ['missing', 'conflict', 'leaf', 'descendants', 'siblings', 'bottom', 'left', 'right', 'nested', 'scroller', 'inner', 'multi', 'percent', 'negative'];
  assert.deepEqual(Array.from(log.matchAll(/^\[([a-z]+)\]$/gm), (m) => m[1]), scenes);
  const expectedSamples = [
    ['section-at-content-edge', 'section-after'], ['sticky-grandchild', 'sticky-parent'],
    ['sticky-second', 'sticky-second-child'], ['bottom-grandchild', 'bottom-sticky'],
    ['left-grandchild', 'left-sticky'], ['right-grandchild', 'right-sticky'],
    ['nested-grandchild', 'nested-sticky'],
    ['scroller-grandchild', 'scroller-sibling'],
    ['inner-mark', 'inner-grandchild'],
    ['multi-grandchild', 'multi-sticky'],
    ['percent-grandchild', 'percent-sticky'],
    ['negative-grandchild', 'negative-sticky'],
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
    assert.ok(summary.includes('scroll_state_revision=' + [5, 13, 16, 13, 15, 15, 22, 22, 26, 26, 26, 26][i - 2] + ' '));
    assert.match(summary, /expected_samples=2 observed_samples=2 matched_samples=2/);
    assert.match(summary, /viewport=360x260 /);
    assert.match(summary, platform === 'android' ? /surface=945x683 / : /drawable=1080x780 /);
    if (platform === 'ios') assert.match(summary, /renderer=metal-drawable-before-compositor/);
    const key = platform === 'android' ? 'run_id' : 'presentation_sequence';
    const tokens = part.match(new RegExp(key + '=[^ ]+', 'g'));
    assert.equal(tokens.length, 3);
    assert.equal(new Set(tokens).size, 1);
  }
  const multi = log.split('[multi]')[1].split('[percent]')[0];
  assert.match(multi, /^SPINON_C125_MULTI multi_matrix=passed descendant_matrix=passed$/m);
  assert.doesNotMatch(multi, /percent_matrix|percent-grandchild/);
  const percent = log.split('[percent]')[1].split('[negative]')[0];
  assert.match(percent, /^SPINON_C125_PERCENT percent_matrix=passed descendant_matrix=passed$/m);
  assert.doesNotMatch(percent, /negative_matrix|negative-grandchild/);
  const negative = log.split('[negative]')[1];
  assert.doesNotMatch(negative, /multi_matrix|multi-grandchild|percent_matrix|percent-grandchild/);
  assert.match(negative, /^SPINON_C125_NEGATIVE negative_matrix=passed descendant_matrix=passed$/m);
  assert.match(negative, /boxes=17 .*scroll_state_revision=26 scroll_offsets=\[0,0;0,0;0,0;312,192\]/);
  if (platform === 'android') {
    assert.ok(negative.includes('sha256=' + hash('android.png')));
    assert.match(negative, /negative-grandchild x_px=85 y_px=216 /);
    assert.match(negative, /negative-sticky x_px=132 y_px=224 /);
  } else {
    assert.match(negative, /negative-grandchild x=97 y=247 /);
    assert.match(negative, /negative-sticky x=151 y=256 /);
  }
  assert.match(negative, /scroll_state_revision=26 /);
  for (const sample of negative.split('\n').filter((row) => row.includes(' sample='))) {
    const actual = sample.match(/ rgba=([\d,]+) /)?.[1];
    assert.ok(actual && sample.includes(' expected=' + actual + ' '));
  }
  assert.match(negative, /sample=negative-grandchild .*rgba=51,85,221,255 .* exact=true/);
  assert.match(negative, /sample=negative-sticky .*rgba=219,51,68,255 .* exact=true/);
  const { installedSha256, on, off } = builds[platform];
  assert.match(installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(installedSha256, on.sha256);
  assert.match(off.sha256, /^[0-9a-f]{64}$/);
  assert.notEqual(on.sha256, off.sha256);
  for (const marker of [
    'SPINON_C125_NEGATIVE', 'spinon_runtime_gpu_host_eval_c12_5_sticky_negative_fixture', 'spinonC125SetNegative',
    'negative-grandchild', platform === 'android' ? 'spinon_c125_negative' : '--spinon-c125-negative',
    oracle.htmlSha256,
  ]) {
    assert.deepEqual(off.markers[marker], []);
    assert.ok(Array.isArray(on.markers[marker]) && on.markers[marker].length > 0);
  }
}
