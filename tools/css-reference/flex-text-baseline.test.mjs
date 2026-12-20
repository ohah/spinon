import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const evidence = path => read('spec/internal/evidence/flex-text-baseline/' + path);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-text-baseline.json'));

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
    const ranges = index === 2 ? [[16,44],[52,104],[112,140],[148,200]] :
      index === 3 ? [[20,52],[64,116]] : [[16,44],[52,104]];
    const spans = ranges.map(([left,right]) => runs(start, end, py => {
      for (let px = x(left); px < x(right); ++px) {
        const [red, green, blue] = image.getPixel(px, py);
        if (red < 55 && green < 78 && blue < 100) return true;
      }
      return false;
    }));
    return { start, end, spans };
  });
}

test('고정한 글꼴과 원본을 사용한 Chrome 기준선과 줄바꿈', () => {
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-text-baseline.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  assert.deepEqual(reference.viewport, [360, 400, 1]);
  const image = decodeRgbaPng(evidence('chrome.png'));
  assert.deepEqual([image.width, image.height], [360, 400]);
  assert.deepEqual(ink(image, 1, [0, 0]).map(r => [r.start, r.end]),
    reference.rows.map(r => [r.rect[1], r.rect[1] + r.rect[3]]));
  assert.deepEqual(reference.rows.map(r => r.rect[3]), [66, 54, 66, 74]);
  assert.deepEqual(reference.wide.rows.map(r => r.rect[3]), [48, 48, 48, 52]);
  assert.deepEqual(reference.negative.rows.map(r => r.rect[3]), [26, 34, 66, 74]);
  assert.equal(reference.after[1] - reference.wide.after[1], 64);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 기본 앱의 두 줄과 한 줄에서 선택한 H의 아래 가장자리가 맞는다', () => {
    const report = JSON.parse(evidence(platform + '.json'));
    const bytes = evidence(platform + '.png');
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
    assert.match(report.draw, /status=0 presented boxes=20 .*runtime_text_count=11 glyph_batch_draw_count=11\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    assert.equal(rows.length, 4);
    for (const [i, row] of rows.entries()) {
      const prev = i === 0 ? origin[1] : rows[i - 1].end;
      assert.ok(Math.abs(row.start - prev - 16 * scale) <= 1);
      for (let j = 0; j < row.spans.length; j += 2) {
        const small = row.spans[j];
        const large = row.spans[j + 1];
        assert.equal(small.length, 2);
        assert.equal(large.length, 1);
        assert.ok(Math.abs(small[1][1] - small[0][1] - 24 * scale) <= 1);
        const last = i === 1 || (i === 2 && j === 2);
        const delta = index => Math.abs(small[index][1] - large[0][1]);
        assert.ok(delta(last ? 1 : 0) <= 1, JSON.stringify(row));
        assert.ok(delta(last ? 0 : 1) >= 24 * scale - 1);
      }
    }
  });
}
