import assert from 'node:assert/strict';
import { test } from 'node:test';
import { platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-color-filters';
const fixture = 'tests/fixtures/css/c23/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));

test('같은 색에 밝기와 반전을 적용하는 순서가 바뀌면 결과가 다르다', () => {
  assert.equal(chrome.agent, 'Chrome/159');
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.deepEqual(chrome.initial[9][0].slice(3), [143, 64, 64]);
  assert.deepEqual(chrome.initial[10][0].slice(3), [255, 245, 186]);
  for (const state of ['initial', 'changed']) {
    assert.equal(chrome[state].length, 15);
    for (const [i, points] of chrome[state].entries()) {
      const x = 12 + (i % 3) * 116, y = 56 + Math.floor(i / 3) * 80;
      assert.deepEqual(points.map(p => p.slice(0, 3)), [
        [x + 12, y + 12, 'article'], [x + 52, y + 32, 'div'], [x + 88, y + 50, 'article'],
      ]);
    }
    // 완전히 투명한 자식도 입력을 받는다.
    assert.deepEqual(chrome[state][13][1].slice(2), ['div', 237, 242, 247]);
  }
});

checkMobileRuns({ name, chrome, boxes: 38, texts: 1, folder: 'c23' });

for (const [platform, { scale, origin }] of Object.entries(platforms)) {
  for (const state of ['initial', 'changed']) {
    test(platform + ' ' + state + ' · 색상 필터 15장 안쪽 45점이 Chrome과 일치한다', t => {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, origin]);
      const screen = decodeRgbaPng(png);
      assert.deepEqual([screen.width, screen.height], report.screen);
      let max = 0;
      for (const [x, y, , ...expected] of chrome[state].flat()) {
        const pixel = screen.getPixel(Math.round(x * scale), origin + Math.round(y * scale));
        assert.equal(pixel[3], 255);
        assert.equal(expected.length, 3);
        const difference = Math.max(...expected.map((value, i) => Math.abs(value - pixel[i])));
        assert.ok(difference <= 3, [x, y] + ' · ' + pixel + ' / ' + expected);
        max = Math.max(max, difference);
      }
      t.diagnostic('채널 최대 차이 ' + max);
    });
  }
}
