import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const folder = new URL('../../spec/internal/evidence/root-html-block-borders/', import.meta.url);
const input = new URL('../../tests/fixtures/css/c04/root-html-block-borders.html', import.meta.url);
const read = (name) => readFileSync(new URL(name, folder));
const sha = (data) => createHash('sha256').update(data).digest('hex');
const chrome = JSON.parse(read('chrome.json'));
const reference = decodeRgbaPng(read('chrome.png'));

// 경계 위의 부분 픽셀과 시스템 글꼴 차이를 제외하고 선 양쪽 표본을 고정한다.
const samples = [
  [16, 90, 'edf2f7'], [32, 90, '244878'], [42, 90, 'ffffff'],
  [294, 90, 'ffffff'], [300, 90, '244878'], [306, 90, 'edf2f7'],
  [180, 22, 'edf2f7'], [180, 26, '244878'], [180, 30, 'ffffff'],
  [180, 106, 'ffffff'], [180, 114, '244878'], [180, 124, 'edf2f7'],
  [44, 48, '10856b'], [148, 48, '10856b'], [80, 32, '10856b'],
  [80, 72, '10856b'], [80, 48, 'a7edd6'], [156, 48, 'ffffff'],
  [28, 136, 'ffddad'], [300, 150, 'ffddad'], [180, 162, 'ffddad'],
  [180, 168, 'c83e25'], [180, 176, 'edf2f7'],
];

test('기준 HTML과 Chrome의 상자 위치, 너비, 표본 색이 일치한다', () => {
  assert.equal(sha(readFileSync(input)), chrome.inputSha256);
  assert.deepEqual(chrome.viewport, [360, 260, 1]);
  assert.deepEqual([reference.width, reference.height], [360, 260]);
  assert.deepEqual(chrome.rows.map(({id, rect, edges}) => [id, rect, edges]), [
    ['panel', [24, 24, 280, 96], [4, 8, 12, 16]],
    ['inset', [40, 28, 112, 48], [8, 8, 8, 8]],
    ['stripe', [24, 132, 280, 40], [0, 0, 8, 0]],
  ]);
  for (const [x, y, hex] of samples) {
    assert.deepEqual(reference.getPixel(x, y), [...Buffer.from(hex, 'hex'), 255], [x, y].join(','));
  }
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 기본 앱 화면의 블록과 테두리가 Chrome 표본과 일치한다', () => {
    const report = JSON.parse(read(platform + '.json'));
    const bytes = read(platform + '.png');
    assert.equal(report.inputSha256, chrome.inputSha256);
    assert.equal(report.captureSha256, sha(bytes));
    assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
    assert.match(report.boot, /SPINON_ROOT_HTML_DEFAULT_APP_BOOT status=pass root_app_marker=ready/);
    assert.match(report.draw, /status=0 presented boxes=6\b/);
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
