import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-block-baseline/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-block-baseline.json'));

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
  const rows = runs(y(0), y(380), py => image.getPixel(x(270), py).slice(0, 3).every(v => v >= 254));
  return rows.map(([start, end], index) => {
    const ranges = index === 2 ? [[23, 61], [80, 132], [151, 189], [208, 260]] :
      index === 3 ? [[80, 132]] : [[28, 56], [80, 132]];
    const spans = ranges.map(([left, right]) => runs(start, end, py => {
      for (let px = x(left); px < x(right); ++px) {
        const [red, green, blue] = image.getPixel(px, py);
        if (red < 55 && green < 78 && blue < 100) return true;
      }
      return false;
    }));
    return { start, end, spans };
  });
}

test('Chrome에서 고정 글꼴로 관찰한 행 높이와 문단 기준선을 확인한다', () => {
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-block-baseline.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  const image = decodeRgbaPng(proof('chrome.png'));
  assert.deepEqual([image.width, image.height, 1], reference.viewport);
  const rows = [0, 5, 10, 25];
  assert.deepEqual(ink(image, 1, [0, 0]).map(r => [r.start, r.end]),
    rows.map(i => reference.narrow.frames[i]).map(([, y, , h]) => [y, y + h]));
  for (const { frames, baselines } of [reference.narrow, reference.wide]) {
    assert.equal(baselines[3][0], baselines[4][0]);
    assert.equal(baselines[8][1], baselines[9][0]);
    assert.equal(baselines[13][0], baselines[17][0]);
    assert.equal(baselines[22][1], baselines[24][0]);
    assert.equal(frames[26][1] + frames[26][3], baselines[29][1]);
  }
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 화면에서 중첩된 네 쌍의 H와 빈 항목을 확인한다', () => {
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
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=32 /);
    assert.match(report.draw, /status=0 presented boxes=32 .*runtime_text_count=12 glyph_batch_draw_count=12\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    assert.equal(rows.length, 4);
    for (const [i, row] of rows.entries()) {
      const prev = i === 0 ? origin[1] : rows[i - 1].end;
      assert.ok(Math.abs(row.start - prev - 16 * scale) <= 1);
      if (i === 3) {
        assert.equal(row.spans[0].length, 1);
        const rule = runs(row.start, row.end, py => {
          const [r, g, b] = image.getPixel(Math.floor(42 * scale), py);
          return r > 240 && g > 150 && g < 200 && b < 110;
        });
        assert.equal(rule.length, 1);
        assert.ok(Math.abs(rule[0][1] - rule[0][0] - 12 * scale) <= 1);
        continue;
      }
      for (let j = 0; j < row.spans.length; j += 2) {
        const small = row.spans[j];
        const large = row.spans[j + 1];
        assert.equal(small.length, 2);
        assert.equal(large.length, 1);
        const separation = (i === 2 ? 30 : 24) * scale;
        assert.ok(Math.abs(small[1][1] - small[0][1] - separation) <= 1);
        const last = i === 1 || (i === 2 && j === 2);
        const delta = index => Math.abs(small[index][1] - large[0][1]);
        assert.ok(delta(last ? 1 : 0) <= 1, JSON.stringify(row));
        assert.ok(delta(last ? 0 : 1) >= separation - 1);
      }
    }
  });
}
