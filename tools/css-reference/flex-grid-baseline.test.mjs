import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-grid-baseline/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-grid-baseline.json'));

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
  const rows = runs(y(0), y(630), py => image.getPixel(x(270), py).slice(0, 3).every(v => v >= 254));
  return rows.map(([start, end], index) => {
    const offset = index === 1 ? 6 : 0;
    const ranges = [[17 + offset, 43 + offset], [49 + offset, 87 + offset], index === 1 ? [193, 242] : [181, 231]];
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
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-grid-baseline.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  const image = decodeRgbaPng(proof('chrome.png'));
  assert.deepEqual([image.width, image.height, 1], reference.viewport);
  const rows = [0, 7, 13, 18, 23, 27];
  assert.deepEqual(ink(image, 1, [0, 0]).map(r => [r.start, r.end]),
    rows.map(i => reference.narrow.frames[i]).map(([, y, , h]) => [y, y + h]));
  for (const [data, rule] of [[reference.narrow, 562], [reference.wide, 578]]) {
    const { frames, baselines } = data;
    for (const [a, b, line] of [[2, 6, 0], [10, 12, 1], [16, 17, 0], [20, 22, 1], [25, 26, 0], [29, 30, 1]]) {
      assert.equal(baselines[a][line], baselines[b][0]);
    }
    assert.deepEqual(frames[31], [16, rule, 304, 6]);
  }
  assert.equal(reference.narrow.baselines[29][1] - reference.narrow.baselines[29][0], 24);
  assert.equal(reference.wide.baselines[29][1] - reference.wide.baselines[29][0], 0);
});

for (const platform of ['android', 'ios']) {
  test((platform === 'android' ? 'Android' : 'iOS') + '의 여섯 행에서 선택한 Grid 셀과 큰 H의 정렬을 확인한다', () => {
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
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=34 /);
    assert.match(report.draw, /status=0 presented boxes=34 .*runtime_text_count=18 glyph_batch_draw_count=18\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    const selection = [[0, 0], [1, 0], [0, 0], [1, 0], [1, 0], [0, 1]];
    const counts = [[3, 1], [2, 1], [2, 1], [2, 1], [0, 1], [2, 0]];
    assert.equal(rows.length, selection.length);
    for (const [i, row] of rows.entries()) {
      const prev = i === 0 ? origin[1] : rows[i - 1].end;
      assert.ok(Math.abs(row.start - prev - (i === 0 ? 16 : 12) * scale) <= 1);
      const large = row.spans.at(-1);
      assert.equal(large.length, 1);
      const delta = span => Math.abs(span[1] - large[0][1]);
      const cells = row.spans.slice(0, 2);
      assert.deepEqual(cells.map(lines => lines.length), counts[i], JSON.stringify(row));
      const [col, line] = selection[i];
      for (const [x, lines] of cells.entries()) {
        for (const [y, span] of lines.entries()) {
          const selected = x === col && y === line;
          assert.ok(selected ? delta(span) <= 1 : delta(span) >= 4 * scale, JSON.stringify(row));
        }
      }
    }
  });
}
