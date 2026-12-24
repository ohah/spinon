import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, runs, near, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const states = ['initial', 'changed'];
const span = ([start, end]) => end - start;
const colors = {
  border: [36, 72, 120], ink: [20, 42, 70], mark: [255, 173, 82], accent: [162, 24, 72],
  button: [167, 214, 255], div: [144, 219, 199],
};
const labels = [[1], [4, 5], [8], [11], [14], [16], [18, 19], [22, 23]];
const markers = [2, 6, 9, 12, null, null, 20, 24];

function scan(image, state, { chrome, mixed, stretch }, scale = 1, top = 0) {
  const px = n => Math.round(n * scale);
  const match = (x, y, name) => {
    const p = image.getPixel(x, y);
    return colors[name].every((value, i) => Math.abs(p[i] - value) <= (name === 'ink' ? 15 : 3));
  };
  const rows = runs(top, top + px(stretch ? 654 : 565), y => match(px(17), y, 'border'));
  assert.equal(rows.length, 9);
  near(rows[0][0], top + px(16));
  const result = [];
  for (const [i, [y, end]] of rows.entries()) {
    if (i > 0) near(y - result[i - 1].bottom, px(12));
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
    const stretchedBlock = stretch && i === 3;
    const lines = stretchedBlock ? 1 : Math.round(((end - y) / scale - 12) / 24);
    if (stretchedBlock) {
      near(end - y, px(72));
    } else if (mixed && i === 0) {
      assert.ok(end - y >= px(36) - 1 && end - y <= px(44) + 1);
    } else {
      near(end - y, px(lines * 24 + 12));
    }
    let accent;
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
      if (stretchedBlock) {
        for (let py = y + px(36); py < end - px(4); py++) {
          for (let x = left + px(4); x < right - px(4); x++) {
            assert.ok(match(x, py, fill), '늘어난 한 줄 블록 아래의 예상 밖 글자 또는 테두리');
          }
        }
      }
      if (mixed && (index === 1 || index === 8)) {
        // 같은 글꼴·다른 색인 세 번째 행도 실제로 두 글자만 강조했는지 확인한다.
        let yMin = end, yMax = y;
        const red = runs(left + px(4), right - px(4), x => {
          let found = false;
          for (let py = y + px(4); py < end - px(4); ++py) {
            if (!match(x, py, 'accent')) continue;
            found = true;
            yMin = Math.min(yMin, py);
            yMax = Math.max(yMax, py);
          }
          return found;
        });
        // Ahem의 네모는 서로 붙으며 모바일의 두 H 사이에는 빈 열이 남는다.
        assert.equal(red.length, scale === 1 ? 1 : 2, '강조 글자 수 오류');
        const xMin = red[0][0], xMax = red.at(-1)[1] - 1;
        accent = [xMax - xMin + 1, yMax - yMin + 1];
        assert.ok(accent[0] > px(8) && accent[1] > px(5), '강조 글자 누락');
        assert.ok(xMin > left + px(14) && xMax < right - px(12), '강조 범위 오류');
        if (scale === 1) near(accent[0], index === 8 ? 32 : state === 'initial' ? 24 : 40);
      }
      widths.push(right - left);
    }
    const marks = bands('mark');
    assert.equal(marks.length, markers[i] === null ? 0 : 1);
    let bottom = end;
    if (marks.length) {
      near(marks[0][0] - frames.at(-1)[1], px(12));
      near(span(marks[0]), px(18));
      // 표식이 한 줄짜리 버튼보다 길 수 있으므로 다음 행까지 확인한다.
      const markY = runs(y, rows[i + 1][0], p => match(marks[0][0] + px(2), p, 'mark'));
      assert.equal(markY.length, 1);
      near(markY[0][0], y);
      bottom = Math.max(end, markY[0][1]);
      near(span(markY[0]), px(stretch && (i === 2 || i === 3) ? 72 : 18));
    }
    result.push({ widths, lines, bottom, accent, mark: marks[0]?.[0] });
  }
  const widths = result.map(r => r.widths[0]);
  near(widths[1], result[1].widths[1]);
  near(widths[2], widths[3]);
  if (!mixed) near(widths[0], widths[state === 'initial' ? 1 : 2]);
  near(widths[4], px(96));
  near(widths[5], widths[2]);
  near(widths[6], result[6].widths[1]);
  assert.ok(widths[1] < widths[4] && widths[4] < widths[2]);
  assert.ok(result[7].widths[0] > result[7].widths[1]);
  assert.ok([2, 3].includes(result[4].lines));
  assert.deepEqual(result.map(r => r.lines), [!mixed && state === 'initial' ? 3 : 1, 3, 1, 1, result[4].lines, 1, 1, 1]);
  return { result, rows };
}

export function checkTextWidths(options) {
  const { name, chrome, mixed } = options;
  const proof = 'spec/internal/evidence/' + name + '/';
  for (const platform of ['chrome', 'android', 'ios']) {
    test(name + ' · ' + platform + ' · 버튼과 블록의 줄 수, 테두리, 표식과 다음 행의 이동', () => {
      const android = platform === 'android';
      const scale = platform === 'chrome' ? 1 : android ? 2.625 : 3;
      const [before, after] = states.map(state => {
        if (platform === 'chrome') {
          const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
          assert.deepEqual([image.width, image.height], [360, 780]);
          return scan(image, state, options);
        }
        const path = proof + state + '/' + platform;
        const report = JSON.parse(read(path + '.json'));
        const png = read(path + '.png');
        assert.equal(report.captureSha256, sha(png));
        const image = decodeRgbaPng(png);
        assert.deepEqual([image.width, image.height], report.screen);
        assert.equal(report.scale, scale);
        assert.deepEqual(report.origin, [0, android ? 128 : 186]);
        return scan(image, state, options, scale, report.origin[1]);
      });
      const { result: previous } = before;
      const { result: next } = after;
      for (let i = 1; i < previous.length; ++i) {
        assert.deepEqual(previous[i].widths, next[i].widths);
        assert.equal(previous[i].lines, next[i].lines);
        assert.equal(previous[i].mark, next[i].mark);
      }
      if (mixed) {
        assert.ok(next[0].widths[0] > previous[0].widths[0]);
        for (let axis = 0; axis < 2; ++axis) {
          assert.ok(next[0].accent[axis] > previous[0].accent[axis]);
          near(previous[2].accent[axis], next[2].accent[axis]);
        }
      }
      near(next[0].mark - previous[0].mark, next[0].widths[0] - previous[0].widths[0]);
      const shift = mixed ? span(before.rows[0]) - span(after.rows[0]) : 48 * scale;
      for (let i = 1; i < before.rows.length; i++) near(before.rows[i][0] - after.rows[i][0], shift);
    });
  }

  checkMobileRuns({ name, chrome, boxes: 29, texts: 12 });
}

// 설치한 앱의 문서·번들·리비전·제출 기록이 두 상태의 화면과 이어지는지 확인한다.
// 긴 문서는 여러 번에 나눠 파싱하므로 첫 화면의 문서 버전이 2보다 크다.
// 아직 한쪽 기기에서만 확인한 문서는 platforms에 그 기기만 적는다. 두 상태의 상자나 텍스트 수가 다르면 boxes와 texts에 차례로 적는다.
export function checkMobileRuns({ name, chrome, boxes, texts, images = 0, firstRevision = 2, changes = 1, treeChanges = changes, folder = 'c14',
  platforms = ['android', 'ios'] }) {
  const fixture = 'tests/fixtures/css/' + folder + '/' + name;
  const proof = 'spec/internal/evidence/' + name + '/';
  test(name + ' · 모바일 앱의 HTML, V8 변경과 실제 화면 제출이 같은 상태를 가리킨다', () => {
    const script = read('examples/bootstrap/root-app.js');
    const changed = Buffer.concat([script, Buffer.from('\n'), read(fixture + '-update.js')]);
    const bundles = new Set();
    for (const state of states) {
      const [revision, treeRevision] = [changes, treeChanges].map(count => firstRevision + (state === 'initial' ? 0 : count));
      const [boxCount, textCount] = [boxes, texts].map(count => [count].flat().at(state === 'initial' ? 0 : -1));
      const assets = [];
      for (const platform of platforms) {
        const report = JSON.parse(read(proof + state + '/' + platform + '.json'));
        const android = platform === 'android';
        assert.equal(report.inputSha256, chrome.inputSha256);
        assert.equal(report.sourceSha256, sha(state === 'initial' ? script : changed));
        assert.equal(report.artifact, android ? 'base.apk' : 'SpinonBootstrap');
        assert.equal(report.device, android ? 'Android API 37 ARM64 AVD' : 'iPhone 17 Pro, iOS 26.2 Simulator');
        assert.match(report.route, /source=index\.html$/);
        assert.match(report.boot, new RegExp('status=pass root_app_marker=ready status=0 layout=ready boxes=' + boxCount + ' '));
        assert.match(report.boot, new RegExp(' document_revision=' + revision + ' '));
        assert.match(report.draw, new RegExp('status=0 presented boxes=' + boxCount + ' '));
        assert.match(report.draw, new RegExp(' document_revision=' + revision + ' render_tree_revision=' + treeRevision + ' '));
        assert.match(report.draw, new RegExp('runtime_image_count=' + images + ' .*runtime_text_count=' + textCount + ' glyph_batch_draw_count=[1-9]\\d*$'));
        assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal .*simulator/);
        assert.match(report.installedSha256, /^[a-f0-9]{64}$/);
        assert.match(report.bundleSha256, /^[a-f0-9]{64}$/);
        assets.push(report.bundleSha256);
      }
      assert.equal(new Set(assets).size, 1);
      bundles.add(assets[0]);
    }
    assert.equal(bundles.size, 2);
  });
}
