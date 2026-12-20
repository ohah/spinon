import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const folder = new URL('../../spec/internal/evidence/root-html-flex/', import.meta.url);
const input = new URL('../../tests/fixtures/css/c04/root-html-flex.html', import.meta.url);
const read = (name) => readFileSync(new URL(name, folder));
const sha = (data) => createHash('sha256').update(data).digest('hex');
const chrome = JSON.parse(readFileSync(new URL('../../tests/fixtures/css/references/root-html-flex.json', import.meta.url)));
const reference = decodeRgbaPng(read('chrome.png'));

// 글꼴과 경계의 부분 픽셀을 피하고 각 줄의 양쪽, 간격, 남은 공간을 함께 확인한다.
const samples = [
  [8, 58, 'edf2f7'], [18, 48, '244878'], [26, 48, 'ffffff'],
  [65, 56, '77b6ec'], [143, 56, '77b6ec'], [152, 56, 'ffffff'],
  [160, 56, 'a7edd6'], [200, 56, 'a7edd6'], [342, 48, '244878'],
  [140, 18, '244878'], [140, 94, '244878'], [60, 128, 'ffddad'],
  [170, 128, 'ffffff'], [282, 128, '244878'], [100, 153, 'ffffff'],
  [100, 176, 'c83e25'], [240, 177, 'ffffff'], [61, 230, 'f2c5cc'],
  [124, 230, 'ffffff'], [210, 233, 'cce6fd'], [260, 215, '10856b'],
  [261, 246, 'ffffff'], [312, 246, 'b393dc'],
];

test('같은 HTML에서 Chrome의 Flex 줄, 순서, 너비와 표본 색을 고정한다', () => {
  assert.equal(sha(readFileSync(input)), chrome.inputSha256);
  assert.deepEqual(chrome.samples.map(s => s.viewport), [[360, 320, 1], [324, 320, 1]]);
  assert.deepEqual([reference.width, reference.height], [360, 320]);
  const rows = Object.fromEntries(chrome.samples[0].rows.map(r => [r.id, r.rect]));
  assert.deepEqual(rows.lead, [28, 40, 118, 32]);
  assert.deepEqual(rows.tail, [158, 32, 174, 48]);
  assert.deepEqual(rows.gold, [16, 112, 128, 32]);
  assert.deepEqual(rows.red, [16, 160, 128, 32]);
  assert.deepEqual(rows.stack, [248, 208, 96, 56]);
  assert.deepEqual(rows.empty, [16, 208, 104, 56]);
  for (const [x, y, hex] of samples) {
    assert.deepEqual(reference.getPixel(x, y), [...Buffer.from(hex, 'hex'), 255], [x, y].join(','));
  }
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 기본 앱 화면의 Flex 항목과 간격이 Chrome 표본과 일치한다', () => {
    const report = JSON.parse(read(platform + '.json'));
    const bytes = read(platform + '.png');
    assert.equal(report.inputSha256, chrome.inputSha256);
    assert.equal(report.captureSha256, sha(bytes));
    assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
    assert.match(report.boot, /SPINON_ROOT_HTML_DEFAULT_APP_BOOT status=pass root_app_marker=ready/);
    assert.match(report.draw, /status=0 presented boxes=16\b.*\bruntime_text_count=2 glyph_batch_draw_count=2\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const image = decodeRgbaPng(bytes);
    const android = platform === 'android';
    assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
    assert.deepEqual([image.width, image.height], report.screen);
    assert.deepEqual(report.origin, android ? [0, 128] : [0, 186]);
    assert.equal(report.scale, android ? 2.625 : 3);
    assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
    const { origin, scale } = report;
    for (const [x, y] of samples) {
      const actual = image.getPixel(Math.floor(origin[0] + x * scale), Math.floor(origin[1] + y * scale));
      const expected = reference.getPixel(x, y);
      assert.ok(actual.every((value, i) => Math.abs(value - expected[i]) <= 1),
        `CSS (${x},${y}) 기준 ${expected}, 화면 ${actual}`);
    }
  });
}
