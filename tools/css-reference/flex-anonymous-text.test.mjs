import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-anonymous-text/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-anonymous-text.json'));

function runs(start, end, present) {
  const intervals = [];
  for (let p = start; p < end; ++p) {
    if (!present(p)) continue;
    const previous = intervals.at(-1);
    if (previous && previous[1] === p) previous[1] = p + 1;
    else intervals.push([p, p + 1]);
  }
  return intervals;
}


function ink(image, scale, origin) {
  const x = css => Math.floor(origin[0] + css * scale);
  const y = css => Math.floor(origin[1] + css * scale);
  const dark = (px, py) => {
    const [r, g, b] = image.getPixel(px, py);
    return r < 75 && g < 115 && b < 160;
  };
  const segments = (a, b, top, bottom, color) => runs(x(a), x(b), px => {
    for (let py = y(top); py < y(bottom); ++py) if (color(px, py)) return true;
    return false;
  });
  const ys = (a, b, top, bottom) => runs(y(top), y(bottom), py => {
    for (let px = x(a); px < x(b); ++px) if (dark(px, py)) return true;
    return false;
  });
  const bars = (top, bottom) => segments(0,340,top,bottom,(px,py) => {
    const [r,g,b]=image.getPixel(px,py);
    return (g>190 && ((g-r>45 && g-b>6) || (b-r>50 && b-g>15))) || (r>235 && g>140 && g<198 && b<135);
  });
  const mixed = bars(18,50);
  const baseline = segments(16,142,68,116,dark);
  const bottoms = baseline.map(([left,right]) => {
    for (let py = y(116)-1; py >= y(68); --py) {
      for (let px = left; px < right; ++px) if (dark(px,py)) return py+1;
    }
    return null;
  });
  return { mixed, labels:segments(16,320,16,52,dark), baseline, bottoms, lines:ys(16,42,132,180),
    wrap:bars(134,165), end:bars(198,230), last:segments(290,324,196,232,dark), rule:ys(245,310,242,258) };
}

test('Chrome에서 숨긴 요소와 공백, 두 너비의 줄 수와 입력 대상을 확인한다', () => {
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-anonymous-text.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  const image = decodeRgbaPng(proof('chrome.png'));
  assert.deepEqual([image.width, image.height, 1], reference.viewport);
  const { narrow, wide } = reference;
  for (const { runs } of [narrow, wide]) {
    assert.deepEqual(runs[3].lines, []);
    assert.equal(runs[0].lines[0][0] + 20, runs[1].lines[0][0]);
    for (const run of runs) assert.deepEqual(run.hits, run.lines.map(() => run.owner));
  }
  assert.deepEqual(narrow.runs[6].lines, [[16,134,20,20],[16,158,20,20]]);
  assert.deepEqual(wide.runs[6].lines, [[16,134,60,20]]);
  const sample = ink(image, 1, [0, 0]);
  assert.deepEqual(sample.mixed, [[16,64],[128,176],[220,268]]);
  assert.deepEqual(sample.lines, [[134,154],[158,178]]);
  assert.deepEqual(sample.rule, [[248,254]]);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 화면에서 직접 쓴 글자와 형제 상자의 순서, 기준선, 줄바꿈을 확인한다', () => {
    const report = JSON.parse(proof(platform + '.json'));
    const bytes = proof(platform + '.png');
    const image = decodeRgbaPng(bytes);
    const android = platform === 'android';
    const { origin, scale } = report;
    assert.equal(report.inputSha256, reference.inputSha256);
    assert.equal(sha(bytes), report.captureSha256);
    assert.deepEqual([image.width, image.height], report.screen);
    assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
    assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
    assert.equal(scale, android ? 2.625 : 3);
    assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
    assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=20 /);
    assert.match(report.draw, /status=0 presented boxes=20 .*runtime_text_count=8 glyph_batch_draw_count=8\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const s = ink(image, scale, origin);
    const close = (a, b) => assert.ok(Math.abs(a - b) <= 1, a + ' / ' + b);
    assert.match(report.installedSha256, /^[0-9a-f]{64}$/);
    assert.equal(s.mixed.length, 3);
    assert.equal(s.labels.length, 3);
    assert.equal(s.baseline.length, 3);
    assert.equal(s.lines.length, 2);
    assert.equal(s.wrap.length, 1);
    assert.equal(s.end.length, 1);
    assert.equal(s.last.length, 1);
    assert.equal(s.rule.length, 1);
    for (const [left, right] of [...s.mixed, ...s.wrap, ...s.end]) close(right - left, 48 * scale);
    const gap = 12 * scale;
    close(s.mixed[0][0], 16 * scale);
    assert.ok(s.mixed[0][1] + gap - 1 <= s.labels[0][0]);
    assert.ok(s.labels[1][1] + gap - 1 <= s.mixed[1][0]);
    assert.ok(s.mixed[1][1] + gap - 1 <= s.labels[2][0]);
    assert.ok(s.labels[2][1] + gap - 1 <= s.mixed[2][0]);
    assert.ok(s.labels[1][0] - s.labels[0][1] < gap);
    close(Math.min(...s.bottoms), Math.max(...s.bottoms));
    close(s.lines[1][0] - s.lines[0][0], 24 * scale);
    close(s.wrap[0][0], 54 * scale);
    assert.ok(s.last[0][0] - s.end[0][1] >= gap - 1);
    assert.ok(Math.abs(s.last[0][1] - 320 * scale) < 2 * scale);
    close(s.rule[0][0], origin[1] + 248 * scale);
    close(s.rule[0][1] - s.rule[0][0], 6 * scale);
  });
}
