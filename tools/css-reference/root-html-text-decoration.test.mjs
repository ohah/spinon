import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, runs, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { hasColor } from './surface-colors.mjs';
import { brokenContents, decorationContents, decorationSamples, decorations, decorationTrees } from './text-decoration-samples.mjs';

const name = 'root-html-text-decoration';
const fixture = 'tests/fixtures/css/c15/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));
const [navy, pink, blue] = ['#244878', '#c9507a', '#a7d6ff'];
const ink = '#142a46';

test('밑줄을 바꿔도 Chrome의 상자와 글자의 자리는 그대로다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 4);
  assert.deepEqual(chrome.initial, chrome.changed);
});

test('선을 비교한 조건이 생성기의 결과와 같다', () => {
  const lines = JSON.parse(read(references + 'text-decoration-lines.json'));
  assert.match(lines.agent, /Chrome\/159\./);
  for (const path of ['Ahem.ttf', 'Roboto-Variable.ttf', 'c15-3/NotoSansKR-VF.ttf']) {
    assert.equal(lines[path], sha(read('tests/fixtures/resources/c15/' + path)));
  }
  const contents = decorationContents();
  const trees = Object.fromEntries(decorationTrees().map((html, i) => ['tree' + i, html]));
  const broken = brokenContents();
  assert.deepEqual(lines.contents, { ...contents, ...trees, ...broken });
  const { samples, ...tables } = decorationSamples(contents, trees, broken);
  for (const [key, table] of Object.entries(tables)) assert.deepEqual(lines[key], table);
  const cases = JSON.parse(read(references + 'text-decoration-lines-cases.json'));
  assert.equal(cases.length, 1615);
  assert.equal(Object.keys(contents).length, Object.keys(decorations).length * 12 + 5);
  assert.deepEqual(cases.map(({ lines, ...sample }) => sample), samples);
  // 화면에서 읽은 줄은 픽셀에 맞춰져 있다. 획이 꽉 찬 Ahem에서는 밑줄이 모두 가려질 수 있다.
  for (const { lines } of cases) {
    assert.equal(lines.length, 3);
    assert.ok(lines.flat().every(([y, height]) => Number.isInteger(y) && Number.isInteger(height)));
  }
  assert.equal(cases.filter(({ lines }) => lines.flat().length).length, 1517);
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 선의 두께가 기기의 픽셀에 맞고 글자의 자리는 바뀌지 않는다', () => {
    const android = platform === 'android';
    const scale = android ? 2.625 : 3;
    const origin = android ? 128 : 186;
    const pages = ['initial', 'changed'].map(state => {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, scale);
      assert.deepEqual(report.origin, [0, origin]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      return image;
    });
    // 문단의 왼쪽 끝은 16px, 너비는 328px이다. 글자와 색이 같은 선은 30px보다 길게 이어지는 구간으로 가려낸다.
    const [left, right] = [16, 344].map(value => Math.round(value * scale));
    const rows = (image, color, [top, bottom], limit = 3) => {
      const spans = y => runs(left, right, x => hasColor(image, x, y, color, limit)).filter(([from, to]) => to - from > 1);
      return runs(origin + Math.round(top * scale), origin + Math.round(bottom * scale),
        y => {
          const lengths = spans(y).map(([from, to]) => to - from);
          return (color === ink ? Math.max(...lengths) : lengths.reduce((sum, length) => sum + length, 0)) > 30 * scale;
        }).map(([from, to]) => ({
        y: from, height: to - from, spans: spans(from),
      }));
    };
    const [before, after] = pages;
    const [title, price, place] = [[16, 68], [80, 112], [124, 188]];
    for (const image of pages) {
      // 제목의 글자는 30px이다. 윗줄과 밑줄이 두 줄씩 글의 처음부터 끝까지 있다. 밑줄 위에는 글자가 놓인다.
      const thin = Math.floor(30 * scale / 10);
      const lines = rows(image, navy, title);
      assert.deepEqual(lines.map(({ height }) => height), [thin, thin, thin, thin]);
      const ends = lines.map(({ spans }) => [spans[0][0], spans.at(-1)[1]]);
      assert.ok(ends.every(([from, to]) => Math.abs(from - ends[0][0]) <= 1 && Math.abs(to - ends[0][1]) <= 1));
      assert.ok(lines.slice(0, 2).every(({ spans }) => spans.length === 1));
      for (const [a, b] of [[0, 1], [2, 3]]) {
        const distance = lines[b].y - lines[a].y;
        assert.ok(Math.abs(distance - (30 * scale / 10 + 1)) <= 1, [platform, distance].join(' '));
      }
      // 가격은 20px이다. 취소선은 글자 위에 놓이고 앞의 가격에만 있다.
      const [through, ...others] = rows(image, pink, price);
      assert.equal(others.length, 0);
      assert.equal(through.height, Math.floor(20 * scale / 10));
      assert.equal(through.spans.length, 1);
      const under = rows(image, ink, price).at(-1);
      assert.equal(under.height, Math.floor(20 * scale / 10));
      const [start] = under.spans.find(([from, to]) => to - from > 30 * scale);
      assert.ok(under.y > through.y && start > through.spans[0][1]);
    }
    // 장소의 밑줄은 g와 p를 피한다. 굵어지면 색이 바뀌고 틈이 넓어진다.
    const [thinLine] = rows(before, ink, place).filter(({ height, spans }) => height === Math.floor(2 * scale) && spans.length > 3);
    const [thickLine] = rows(after, pink, place);
    assert.equal(rows(before, pink, place).length, 0);
    assert.equal(thickLine.height, Math.round(5 * scale));
    const covered = ({ spans }) => spans.reduce((sum, [from, to]) => sum + to - from, 0);
    assert.ok(thickLine.spans.length >= 3 && covered(thickLine) < covered(thinLine));
    assert.ok(Math.abs(thickLine.spans[0][0] - thinLine.spans[0][0]) <= 1);
    // 선이 지나가지 않는 줄에서는 두 화면의 글자가 같다.
    let compared = 0;
    const clear = origin + Math.round(place[0] * scale);
    for (let y = clear; y < clear + Math.round(20 * scale); ++y) {
      for (let x = left; x < right; x += 1) {
        assert.deepEqual(before.getPixel(x, y), after.getPixel(x, y));
        if (!hasColor(before, x, y, blue)) ++compared;
      }
    }
    assert.ok(compared > 1_000);
  });
}

checkMobileRuns({ name, chrome, boxes: 7, texts: 4, folder: 'c15' });
