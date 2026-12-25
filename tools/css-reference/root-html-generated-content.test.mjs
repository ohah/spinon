import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { cardStyle, cell, generatedCards, scale as phoneScale, scaledCards, step } from './generated-content-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';

const name = 'root-html-generated-content';
const fixture = 'tests/fixtures/css/c12/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('단계를 끝내고 속성을 바꿔도 요소의 상자는 그대로이고 글만 달라진다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 8);
  assert.deepEqual(chrome.changed.map(({ box }) => box), chrome.initial.map(({ box }) => box));
});

test('비교한 카드가 생성기의 결과와 같다', () => {
  const pixels = JSON.parse(read(references + 'generated-content.json'));
  assert.match(pixels.agent, /Chrome\/159\./);
  assert.deepEqual([pixels.cell, pixels.step, pixels.style], [cell, step, cardStyle]);
  const cards = generatedCards();
  assert.deepEqual(pixels.cases.map(({ html }) => html), cards);
  assert.equal(cards.length, 462);
  const hits = pixels.cases.map(({ hits }) => hits).join('');
  assert.equal(hits.length, cards.length * (cell[0] / step) * (cell[1] / step));
  assert.ok(hits.split('?').length - 1 < hits.length / 10);
  const phone = JSON.parse(read(references + 'generated-content-2.625.json'));
  assert.equal(phone.scale, phoneScale);
  assert.deepEqual(phone.cases.map(({ html }) => html), scaledCards(cards));
  // 픽셀은 같은 행의 수와, 같은 색이 이어지는 열의 수로 줄여 적었다.
  for (const [{ cases }, ratio] of [[pixels, 1], [phone, phoneScale]]) {
    for (const { html, pixels: rows } of cases) {
      assert.equal(rows.reduce((sum, [count]) => sum + count, 0), cell[1] * ratio, html);
      assert.ok(rows.every(([, runs]) => runs.reduce((sum, run, i) => sum + (i % 2 ? 0 : run), 0) === cell[0] * ratio), html);
    }
  }
});

const colors = { mark: [201, 80, 122], done: [47, 133, 90], line: [169, 184, 201], paper: [255, 255, 255] };

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 덧붙인 머리표와 선, 점, 꼬리표가 제자리에 있다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const boxes = chrome[state].map(({ box }) => box);
      const at = (x, y) => screens.device.getPixel(Math.round(x * scale), origin + Math.round(y * scale)).slice(0, 3);
      const isColor = (x, y, color, label) => assert.ok(at(x, y).every((value, i) => Math.abs(value - colors[color][i]) <= 2), [platform, state, label, at(x, y)].join(' '));
      isColor(19, 32, 'mark', '제목의 머리표');
      isColor(100, boxes[6][1] + 10, 'line', '글의 왼쪽 선');
      isColor(280, boxes[6][1] + 10, 'line', '글의 오른쪽 선');
      boxes.slice(2, 6).forEach(([, y], i) => {
        const isDone = i < (state === 'changed' ? 3 : 2);
        isColor(25, y + 18, isDone ? 'done' : 'paper', '점 ' + i);
        if (i) isColor(25, y, 'line', '점 사이의 선 ' + i);
        // 꼬리표의 바탕이 글 뒤에 있는지 본다. 글의 너비는 기기의 글꼴이 정한다.
        const tag = Array.from({ length: 180 }, (_, x) => at(60 + x, y + 12)).filter(color => color.every((value, j) => Math.abs(value - colors.done[j]) <= 2));
        assert.equal(tag.length > 6, isDone, state + ' 꼬리표 ' + i);
      });
      // 글자가 있는 곳을 뺀 상자와 바탕, 덧붙인 장식
      const texts = [...boxes.slice(0, 1).map(([x, y, width, height]) => [x + 14, y, x + width, y + height]), ...boxes.slice(2, 6).map(([x, y, , height]) => [x, y, x + 140, y + height]), [boxes[6][0] + 120, boxes[6][1], boxes[6][0] + 176, boxes[6][1] + 20], [boxes[7][0] + 16, boxes[7][1] + 12, boxes[7][0] + 280, boxes[7][1] + 36]];
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, boxes[7][1] + boxes[7][3]], texts, 3);
      // 다른 것은 둥근 모서리의 곡선 위에서 섞인 픽셀이다.
      assert.ok(different.length < 400, platform + ' ' + state + ' ' + different.length);
      assert.deepEqual(different.filter(([, , difference]) => difference > 12), [], platform + ' ' + state);
      assert.ok(compared > 400_000, String(compared));
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 21, texts: [8, 8], folder: 'c12', changes: 2, platforms: confirmed });
