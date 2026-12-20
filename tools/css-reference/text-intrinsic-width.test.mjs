import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, runs, near, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const fixture = 'tests/fixtures/css/c14/text-intrinsic-width';
const reference = 'tests/fixtures/css/references/text-intrinsic-width';
const proof = 'spec/internal/evidence/text-intrinsic-width/';
const chrome = JSON.parse(read(reference + '.json'));
const states = ['initial', 'changed'];
const span = ([start, end]) => end - start;

test('고정 글꼴, 입력, 너비 조건과 Chrome 기준의 대응', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual(chrome.initial[1].box, [16, 16, 68, 84]);
  assert.deepEqual(chrome.changed[1].box, [16, 16, 164, 36]);
  const samples = JSON.parse(read(reference + '-cases.json'));
  const keys = new Set();
  for (const { tag, layout, parent, style, width, box, lines } of samples) {
    assert.ok(['div', 'button'].includes(tag));
    assert.ok(['flex', 'column', 'stretch', 'column-reverse', 'row-reverse', 'block'].includes(layout));
    assert.ok([52, 94, 136, 214].includes(parent));
    assert.ok(['auto', 'min-content', 'max-content', 'fit-content'].includes(width));
    assert.ok(['', 'white-space:nowrap', 'box-sizing:content-box', 'padding:0;border:0',
      'max-width:112px', 'min-width:106px', 'font-size:12px', 'word-break:break-all'].includes(style));
    assert.equal(box.length, 2);
    assert.ok(lines.length > 0);
    assert.equal(box[1], lines.length * 24 + (style === 'padding:0;border:0' ? 0 : 12));
    keys.add([tag, layout, parent, style, width].join('/'));
  }
  assert.equal(keys.size, 1536);
  assert.equal(samples.length, keys.size);
});

const colors = {
  border: [36, 72, 120], ink: [20, 42, 70], mark: [255, 173, 82],
  button: [167, 214, 255], div: [144, 219, 199],
};
const labels = [[1], [4, 5], [8], [11], [14], [16], [18, 19], [22, 23]];
const markers = [2, 6, 9, 12, null, null, 20, 24];

function scan(image, state, scale = 1, top = 0) {
  const px = n => Math.round(n * scale);
  const match = (x, y, name) => {
    const p = image.getPixel(x, y);
    return colors[name].every((value, i) => Math.abs(p[i] - value) <= (name === 'ink' ? 15 : 3));
  };
  const rows = runs(top, top + px(565), y => match(px(17), y, 'border'));
  assert.equal(rows.length, 9);
  near(rows[0][0], top + px(16));
  const result = [];
  for (const [i, [y, end]] of rows.entries()) {
    if (i > 0) near(y - rows[i - 1][1], px(12));
    const bands = color => runs(0, px(332), x => match(x, y + px(1), color));
    const frames = bands('border');
    near(frames[0][0], px(16));
    if (i === 8) {
      assert.equal(frames.length, 1);
      near(span(frames[0]), px(304));
      near(end - y, px(6));
      break;
    }
    assert.equal(frames.length, labels[i].length);
    const widths = [];
    const lines = Math.round(((end - y) / scale - 12) / 24);
    near(end - y, px(lines * 24 + 12));
    for (const [k, [left, right]] of frames.entries()) {
      const index = labels[i][k];
      if (k) near(left - frames[k - 1][1], px(12));
      const fill = [4, 11, 19].includes(index) ? 'div' : 'button';
      assert.ok(match(left + px(4), y + px(4), fill), fill + ' ' + index);
      near(span(runs(y, end, p => match(right - px(1), p, 'border'))[0]), end - y);
      near(span(runs(left, right, x => match(x, end - px(1), 'border'))[0]), right - left);
      if (scale === 1) {
        const ref = chrome[state][index];
        [left, y, right - left, end - y].forEach((v, j) => near(v, ref.box[j]));
        assert.equal(ref.lines.length, lines);
      }
      // 한 줄씩 검사해 한글 자소 사이의 빈 픽셀을 별도의 줄로 세지 않는다.
      for (let line = 0; line < lines; ++line) {
        const ink = runs(y + px(6 + 24 * line), y + px(30 + 24 * line), p => {
          for (let x = left + px(5); x < right - px(5); x++) if (match(x, p, 'ink')) return true;
          return false;
        });
        assert.ok(ink.reduce((sum, range) => sum + span(range), 0) >= px(4), '글자 누락 ' + index);
      }
      widths.push(right - left);
    }
    const marks = bands('mark');
    assert.equal(marks.length, markers[i] === null ? 0 : 1);
    if (marks.length) {
      near(marks[0][0] - frames.at(-1)[1], px(12));
      near(span(marks[0]), px(18));
      const markY = runs(y, end, p => match(marks[0][0] + px(2), p, 'mark'));
      assert.equal(markY.length, 1);
      near(span(markY[0]), px(18));
    }
    result.push({ widths, lines, mark: marks[0]?.[0] });
  }
  const widths = result.map(r => r.widths[0]);
  near(widths[1], result[1].widths[1]);
  near(widths[2], widths[3]);
  near(widths[0], widths[state === 'initial' ? 1 : 2]);
  near(widths[4], px(96));
  near(widths[5], widths[2]);
  near(widths[6], result[6].widths[1]);
  assert.ok(widths[1] < widths[4] && widths[4] < widths[2]);
  assert.ok(result[7].widths[0] > result[7].widths[1]);
  assert.ok([2, 3].includes(result[4].lines));
  assert.deepEqual(result.map(r => r.lines), [state === 'initial' ? 3 : 1, 3, 1, 1, result[4].lines, 1, 1, 1]);
  return { result, rows };
}

for (const platform of ['chrome', 'android', 'ios']) {
  test(platform + ' · 버튼과 블록의 줄 수, 테두리, 표식과 다음 행의 이동', () => {
    const android = platform === 'android';
    const scale = platform === 'chrome' ? 1 : android ? 2.625 : 3;
    const [before, after] = states.map(state => {
      if (platform === 'chrome') {
        const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
        assert.deepEqual([image.width, image.height], [360, 780]);
        return scan(image, state);
      }
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      return scan(image, state, scale, report.origin[1]);
    });
    const { result: previous } = before;
    const { result: next } = after;
    assert.deepEqual(previous.slice(1), next.slice(1));
    near(next[0].mark - previous[0].mark, next[0].widths[0] - previous[0].widths[0]);
    for (let i = 1; i < before.rows.length; i++) near(before.rows[i][0] - after.rows[i][0], 48 * scale);
  });
}

test('모바일 앱의 HTML, V8 변경과 실제 화면 제출이 같은 상태를 가리킨다', () => {
  const script = read('examples/bootstrap/root-app.js');
  const changed = Buffer.concat([script, Buffer.from('\n'), read(fixture + '-update.js')]);
  const bundles = new Set();
  for (const state of states) {
    const revision = state === 'initial' ? 2 : 3;
    const assets = [];
    for (const platform of ['android', 'ios']) {
      const report = JSON.parse(read(proof + state + '/' + platform + '.json'));
      const android = platform === 'android';
      assert.equal(report.inputSha256, chrome.inputSha256);
      assert.equal(report.sourceSha256, sha(state === 'initial' ? script : changed));
      assert.equal(report.artifact, android ? 'base.apk' : 'SpinonBootstrap');
      assert.equal(report.device, android ? 'Android API 37 ARM64 AVD' : 'iPhone 17 Pro, iOS 26.2 Simulator');
      assert.match(report.route, /source=index\.html$/);
      assert.match(report.boot, /status=pass root_app_marker=ready status=0 layout=ready boxes=29 /);
      assert.match(report.boot, new RegExp(' document_revision=' + revision + ' '));
      assert.match(report.draw, /status=0 presented boxes=29 /);
      assert.match(report.draw, new RegExp(' document_revision=' + revision + ' render_tree_revision=' + revision + ' '));
      assert.match(report.draw, /runtime_text_count=12 glyph_batch_draw_count=[1-9]\d*$/);
      assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal .*simulator/);
      assert.match(report.installedSha256, /^[a-f0-9]{64}$/);
      assert.match(report.bundleSha256, /^[a-f0-9]{64}$/);
      assets.push(report.bundleSha256);
    }
    assert.equal(assets[0], assets[1]);
    bundles.add(assets[0]);
  }
  assert.equal(bundles.size, 2);
});
