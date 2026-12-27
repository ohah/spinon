import assert from 'node:assert/strict';
import { test } from 'node:test';
import { platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-clip-path';
const fixture = 'tests/fixtures/css/c23/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
const counts = { initial: 677, changed: 652 };

test('도형이 사라지거나 다시 나타난 자리의 색과 입력 대상이 함께 바뀐다', () => {
  assert.equal(chrome.agent, 'Chrome/159');
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.deepEqual(chrome.colors, { a: [46, 113, 151], d: [245, 158, 81], o: [215, 227, 238] });
  assert.deepEqual(chrome.xs, [5, 15, 27, 41, 51, 63, 75, 89, 99]);
  assert.deepEqual(chrome.ys, [5, 10, 20, 32, 43, 54, 59]);
  assert.equal(chrome.initial[9].join(''), 'o'.repeat(63));
  assert.deepEqual(chrome.initial[9], chrome.changed[11]);
  assert.deepEqual(chrome.initial[11], chrome.changed[9]);
  assert.equal(chrome.changed[9][3], 'aadddddaa');
  for (const state of Object.keys(counts)) {
    assert.equal(chrome[state].length, 12);
    for (const rows of chrome[state]) {
      assert.equal(rows.length, 7);
      for (const row of rows) assert.match(row, /^[aod-]{9}$/);
      assert.ok(rows.join('').replaceAll('-', '').length >= 24);
    }
  }
});

checkMobileRuns({ name, chrome, boxes: 43, texts: 1, folder: 'c23' });

for (const [platform, { scale, origin }] of Object.entries(platforms)) {
  for (const [state, count] of Object.entries(counts)) {
    test(platform + ' ' + state + ' · 자른 안쪽과 바깥쪽 ' + count + '점이 Chrome과 일치한다', t => {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, origin]);
      const screen = decodeRgbaPng(png);
      assert.deepEqual([screen.width, screen.height], report.screen);
      let max = 0, compared = 0;
      const wrong = [];
      for (const [index, rows] of chrome[state].entries()) {
        const x = 12 + index % 3 * 116, y = 56 + Math.floor(index / 3) * 80;
        for (const [j, row] of rows.entries()) {
          for (const [k, hit] of [...row].entries()) {
            if (hit === '-') continue;
            const px = x + chrome.xs[k], py = y + chrome.ys[j];
            const pixel = screen.getPixel(Math.round(px * scale), origin + Math.round(py * scale));
            assert.equal(pixel[3], 255);
            const expected = chrome.colors[hit];
            const diff = Math.max(...expected.map((value, i) => Math.abs(value - pixel[i])));
            if (diff > 3) wrong.push([index, px, py, pixel, expected]);
            max = Math.max(max, diff);
            ++compared;
          }
        }
      }
      t.diagnostic('채널 최대 차이 ' + max);
      assert.equal(compared, count);
      assert.equal(wrong.length, 0, JSON.stringify(wrong.slice(0, 5)));
    });
  }
}
