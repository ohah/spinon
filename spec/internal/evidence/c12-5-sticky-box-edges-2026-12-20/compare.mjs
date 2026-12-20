import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeRgbaPng } from '../../../../tools/css-reference/read-png-rgba.mjs';

const file = (path) => readFileSync(new URL(path, import.meta.url));
const hash = (path) => createHash('sha256').update(file(path)).digest('hex');
const read = (path) => JSON.parse(file(path));
const oracle = read('../../../../tests/fixtures/css/references/c12-5-sticky-box-edges.json');
assert.equal(hash('../../../../tests/fixtures/css/c12/position-sticky-box-edges.html'), oracle.htmlSha256);
assert.deepEqual(oracle.viewport, [360, 260, 1]);
assert.equal(oracle.states.length, 27);
const last = oracle.states.at(-1);
assert.deepEqual(last.offsets, [0, 0, 241, 163]);
assert.deepEqual(oracle.innerSize, [256, 144, 612, 566]);
assert.deepEqual(last.frames.sticky, [39, 90, 120, 48]);
assert.deepEqual(last.frames.grandchild, [91, 100, 50, 22]);
assert.deepEqual(last.hits.slice(0, 8), ['section', 'section', 'sticky', 'sticky', 'sticky', 'sticky', 'child', 'child']);
assert.equal(new Set(oracle.points.map(String)).size, 32);

const chrome = decodeRgbaPng(file('chrome.png'));
assert.deepEqual([chrome.width, chrome.height], [360, 260]);
const colors = new Set(['db3344', '3355dd', 'ffb833', '249b75', '6234b6']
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
      const visible = x >= 39 && x < 159 && y >= 90 && y < 138;
      const border = visible && (x < 41 || x >= 155 || y < 92 || y >= 134);
      assert.equal(String(actual) === '98,52,182,255', border, name + ' 테두리 (' + x + ', ' + y + ')');
      assert.equal(colors.has(String(expected)), visible);
      if (!colors.has(String(expected)) && !colors.has(String(actual))) continue;
      assert.deepEqual(actual, expected, `${name} 색상 불일치 (${x}, ${y})`);
      seen.add(String(actual));
      count++;
    }
  }
  assert.equal(differences, 0, name + " 전체 화면 차이");
  assert.deepEqual(seen, colors);
  assert.equal(count, 120 * 48);
  console.log(`${name}에서 전체 93,600개 중심과 32개 지점, 고정 블록의 CSS 픽셀 중심 ${count}개가 일치합니다.`);
}

assert.deepEqual(chrome.getPixel(107, 106), [51, 85, 221, 255]);
assert.deepEqual(chrome.getPixel(39, 100), [98, 52, 182, 255]);
const android = decodeRgbaPng(file('android.png'));
assert.deepEqual([android.width, android.height], [945, 683]);
compare('Android PixelCopy', android, 0, 0, 945, 683);
const ios = decodeRgbaPng(file('ios.png'));
assert.deepEqual([ios.width, ios.height], [1206, 2622]);
compare('iOS 화면 캡처', ios, 63, 921, 1080, 780);
const builds = read('builds.json');
assert.equal(builds.chrome, oracle.browser);
assert.equal(hash('../../../../tests/fixtures/css/references/c12-5-sticky-box-edges.json'), builds.referenceSha256);
for (const name of ['chrome.png', 'android.png', 'ios.png', 'android.log', 'ios.log']) {
  assert.equal(hash(name), builds.files[name], name);
}
for (const platform of ['android', 'ios']) {
  const log = file(platform + '.log').toString();
  assert.match(log, /rejected=missing-sticky-route/);
  assert.match(log, /rejected=conflicting-scenes/);
  assert.equal(log.match(/SUMMARY status=matched/g)?.length, 13);
  const scenes = ['missing', 'conflict', 'leaf', 'descendants', 'siblings', 'bottom', 'left', 'right', 'nested', 'scroller', 'inner', 'multi', 'percent', 'negative', 'edges'];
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
    ['edges-border', 'edges-grandchild'],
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
    assert.ok(summary.includes('scroll_state_revision=' + [5, 13, 16, 13, 15, 15, 22, 22, 26, 26, 26, 26, 26][i - 2] + ' '));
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
  const negative = log.split('[negative]')[1].split('[edges]')[0];
  assert.match(negative, /^SPINON_C125_NEGATIVE negative_matrix=passed descendant_matrix=passed$/m);
  assert.doesNotMatch(negative, /edges_matrix|edges-grandchild/);
  const edges = log.split('[edges]')[1];
  assert.doesNotMatch(edges, /multi_matrix|multi-grandchild|percent_matrix|percent-grandchild|negative_matrix|negative-grandchild/);
  assert.match(edges, /^SPINON_C125_EDGES edges_matrix=passed descendant_matrix=passed$/m);
  assert.match(edges, /boxes=17 .*scroll_state_revision=26 scroll_offsets=\[0,0;0,0;0,0;241,163\]/);
  if (platform === 'android') {
    assert.ok(edges.includes('sha256=' + hash('android.png')));
    assert.match(edges, /edges-grandchild x_px=282 y_px=279 /);
    assert.match(edges, /edges-border x_px=103 y_px=264 /);
  } else {
    assert.match(edges, /edges-grandchild x=322 y=319 /);
    assert.match(edges, /edges-border x=118 y=301 /);
  }
  assert.match(edges, /scroll_state_revision=26 /);
  for (const sample of edges.split('\n').filter((row) => row.includes(' sample='))) {
    const actual = sample.match(/ rgba=([\d,]+) /)?.[1];
    assert.ok(actual && sample.includes(' expected=' + actual + ' '));
  }
  assert.match(edges, /sample=edges-grandchild .*rgba=51,85,221,255 .* exact=true/);
  assert.match(edges, /sample=edges-border .*rgba=98,52,182,255 .* exact=true/);
  const { installedSha256, on, off } = builds[platform];
  assert.match(installedSha256, /^[0-9a-f]{64}$/);
  assert.equal(installedSha256, on.sha256);
  assert.match(off.sha256, /^[0-9a-f]{64}$/);
  assert.notEqual(on.sha256, off.sha256);
  for (const marker of [
    'SPINON_C125_EDGES', 'spinon_runtime_gpu_host_eval_c12_5_sticky_edges_fixture', 'spinonC125SetEdges',
    'edges-grandchild', 'edges-border', platform === 'android' ? 'spinon_c125_edges' : '--spinon-c125-edges',
    oracle.htmlSha256,
  ]) {
    assert.deepEqual(off.markers[marker], []);
    assert.ok(Array.isArray(on.markers[marker]) && on.markers[marker].length > 0);
  }
}

const environment = file('environment.log').toString();
assert.equal(hash('environment.log'), builds.files['environment.log']);
assert.doesNotMatch(environment, new RegExp(builds.ios.installedSha256));
assert.match(environment, /sequence=8 status=-12 [\s\S]*QUEUE_FAILURE lane=runtime message=status=-12 [\s\S]*sequence=10 status=0 .*boxes=17[\s\S]*SUMMARY status=matched .*presentation_sequence=10 /);

const races = file('superseded.log').toString();
assert.equal(hash('superseded.log'), builds.files['superseded.log']);
const runs = [...races.matchAll(/^\[(\w+)\]\n([\s\S]*?)(?=^\[|(?![\s\S]))/gm)];
assert.deepEqual(runs.map((m) => m[1]), ['initial', 'once', 'before', 'limit']);
const injection = new Set();
for (const [, name, run] of runs) {
  const binary = run.match(/^binary=([0-9a-f]{64})$/m)?.[1];
  assert.ok(binary && binary !== builds.ios.installedSha256);
  assert.match(run, /^log=[0-9a-f]{64}$/m);
  if (name === 'initial') {
    assert.match(run, /REQUESTED .*samples=2[\s\S]*status=-12 [\s\S]*status=0 presented boxes=16 [\s\S]*stage=sample-count/);
    assert.doesNotMatch(run, /SUMMARY status=matched/);
    continue;
  }
  injection.add(binary);
  const requested = [...run.matchAll(/REQUESTED .*presentation_sequence=(\d+).*samples=2/g)];
  const retries = [...run.matchAll(/RETRY attempt=(\d+) discarded=(true|false)/g)];
  assert.equal(requested.length, { once: 2, before: 1, limit: 4 }[name]);
  assert.deepEqual(retries.map((m) => Number(m[1])), name === 'limit' ? [1, 2, 3] : [1]);
  for (const m of retries) assert.equal(m[2], name === 'before' ? 'false' : 'true');
  const drops = [...run.matchAll(/DRAW generation=\d+ status=-12 (.*)/g)];
  assert.equal(drops.length, name === 'limit' ? 4 : 1);
  for (const m of drops) assert.equal(m[1].startsWith('readback=discarded '), name !== 'before');
  if (name === 'once') assert.match(run, /REQUESTED [^\n]+\n[^\n]+readback=discarded [^\n]+\n[^\n]+discarded=true [^\n]+\n[^\n]+DRAW_SUPERSEDED [^\n]+\n[^\n]+REQUESTED /);
  if (name === 'limit') {
    assert.match(run, /ERROR stage=draw-superseded generation=\d+ retries=3/);
    assert.doesNotMatch(run, /SUMMARY status=matched|METAL_PIXEL_SAMPLE /);
  } else {
    assert.doesNotMatch(run, /METAL_PIXEL_ERROR|exact=false/);
    const samples = [...run.matchAll(/METAL_PIXEL_SAMPLE .*presentation_sequence=(\d+) sample=([^ ]+) .*exact=true/g)];
    assert.deepEqual(samples.map((m) => m[2]), ['scroller-grandchild', 'scroller-sibling']);
    for (const m of samples) assert.equal(m[1], requested.at(-1)[1]);
    assert.match(run, /SUMMARY status=matched .*scroll_state_revision=22 .*matched_samples=2/);
  }
}
assert.equal(injection.size, 1);
