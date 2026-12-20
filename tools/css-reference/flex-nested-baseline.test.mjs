import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-nested-baseline/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-nested-baseline.json'));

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
  const rows = runs(y(0), y(510), py => image.getPixel(x(270), py).slice(0, 3).every(v => v >= 254));
  return rows.map(([start, end], index) => {
    const ranges = index === 4 ? [[24, 48], [54, 78], [109, 159]] : [[25, 59], [109, 159]];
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

test('Chrome의 고정 글꼴로 두 너비의 기준선과 후속 블록 위치를 확인한다', () => {
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-nested-baseline.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  const image = decodeRgbaPng(proof('chrome.png'));
  assert.deepEqual([image.width, image.height, 1], reference.viewport);
  const rows = [0, 7, 14, 20, 26];
  assert.deepEqual(ink(image, 1, [0, 0]).map(r => [r.start, r.end]),
    rows.map(i => reference.narrow.frames[i]).map(([, y, , h]) => [y, y + h]));
  for (const [data, rule, ordered] of [[reference.narrow, 478, 17], [reference.wide, 392, 18]]) {
    const { frames, baselines } = data;
    for (const [a, b] of [[4, 6], [12, 13], [ordered, 19], [23, 25], [30, 34], [31, 34]]) {
      assert.equal(baselines[a][0], baselines[b][0]);
    }
    assert.deepEqual(frames[35], [16, rule, 304, 6]);
  }
});

for (const platform of ['android', 'ios']) {
  test(platform + ' 화면에서 다섯 행의 H 정렬과 빈 Flex를 확인한다', () => {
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
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=38 /);
    assert.match(report.draw, /status=0 presented boxes=38 .*runtime_text_count=16 glyph_batch_draw_count=16\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    assert.equal(rows.length, 5);
    for (const [i, row] of rows.entries()) {
      const prev = i === 0 ? origin[1] : rows[i - 1].end;
      assert.ok(Math.abs(row.start - prev - (i === 0 ? 16 : 12) * scale) <= 1);
      const large = row.spans.at(-1);
      assert.equal(large.length, 1);
      const delta = span => Math.abs(span[1] - large[0][1]);
      if (i === 4) {
        for (const small of row.spans.slice(0, 2)) {
          assert.equal(small.length, 1);
          assert.ok(delta(small[0]) <= 1, JSON.stringify(row));
        }
      } else {
        const small = row.spans[0];
        assert.equal(small.length, 2);
        assert.ok(delta(small[i % 2]) <= 1, JSON.stringify(row));
        assert.ok(delta(small[1 - i % 2]) >= 30 * scale);
      }
    }
  });
}
