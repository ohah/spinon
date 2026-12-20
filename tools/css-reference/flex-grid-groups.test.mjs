import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const read = path => readFileSync(new URL('../../' + path, import.meta.url));
const proof = name => read('spec/internal/evidence/flex-grid-groups/' + name);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const reference = JSON.parse(read('tests/fixtures/css/references/flex-grid-groups.json'));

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
  return rows.map(([start, end]) => {
    const ranges = [[17, 43], [49, 87], [181, 231]];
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
  assert.equal(reference.inputSha256, sha(read('tests/fixtures/css/c10/flex-grid-groups.html')));
  assert.equal(reference.fontSha256, sha(read('tests/fixtures/resources/c15/Ahem.ttf')));
  const image = decodeRgbaPng(proof('chrome.png'));
  assert.deepEqual([image.width, image.height, 1], reference.viewport);
  const rows = [0, 5, 10, 15, 20, 25];
  assert.deepEqual(ink(image, 1, [0, 0]).map(r => [r.start, r.end]),
    rows.map(i => reference.narrow.frames[i]).map(([, y, , h]) => [y, y + h]));
  assert.equal(new Set(reference.edgeCases.map(item => item.scene)).size, 50);
  for (const { frames, baselines } of [reference.narrow, reference.wide]) {
    for (const [a, b, line] of [
      [2, 4, 0], [3, 4, 0], [7, 9, 1], [8, 9, 1], [13, 14, 0], [17, 19, 1],
      [22, 24, 0], [23, 24, 0], [27, 28, 1], [29, 31, 0], [30, 31, 0],
    ]) {
      assert.equal(baselines[a][line], baselines[b][0]);
    }
    assert.equal(baselines[14][0] - baselines[12][0], 6);
    assert.equal(baselines[19][0] - baselines[18][0], 32);
    assert.deepEqual(frames[32], [16, 546, 304, 6]);
  }
  for (const cell of [2, 7, 17, 27]) {
    assert.equal(reference.narrow.baselines[cell][1] - reference.narrow.baselines[cell][0], 24);
    assert.equal(reference.wide.baselines[cell][1] - reference.wide.baselines[cell][0], 0);
  }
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
    assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=36 /);
    assert.match(report.draw, /status=0 presented boxes=36 .*runtime_text_count=21 glyph_batch_draw_count=21\b/);
    for (const field of ['document_revision', 'environment_revision', 'generation']) {
      const token = report.boot.split(' ').find(value => value.startsWith(field + '='));
      assert.ok(token && report.draw.split(' ').includes(token), field);
    }
    const rows = ink(image, scale, origin);
    // 각 열에서 큰 H와 정렬할 줄의 번호입니다. 비참여 셀은 골라내야 합니다.
    const selection = [[0, 0], [1, 0], [null, 0], [1, null], [0, 0], [2, 1]];
    const counts = [[2, 1], [2, 1], [1, 1], [2, 1], [1, 1], [3, 2]];
    assert.equal(rows.length, selection.length);
    for (const [i, row] of rows.entries()) {
      const prev = i === 0 ? origin[1] : rows[i - 1].end;
      assert.ok(Math.abs(row.start - prev - (i === 0 ? 16 : 12) * scale) <= 1);
      const [left, right, large] = row.spans;
      assert.equal(large.length, 1);
      assert.deepEqual([left.length, right.length], counts[i], JSON.stringify(row));
      for (const [col, lines] of [left, right].entries()) {
        for (const [line, span] of lines.entries()) {
          const delta = Math.abs(span[1] - large[0][1]);
          assert.ok(selection[i][col] === line ? delta <= 1 : delta >= 4 * scale, JSON.stringify(row));
        }
      }
      if (i === 5) assert.ok(Math.abs(left[1][1] - right[0][1]) <= 1);
    }
  });
}
