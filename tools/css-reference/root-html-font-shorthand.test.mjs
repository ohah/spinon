import assert from 'node:assert/strict';
import { test } from 'node:test';
import { differentPixels, loadScreens, platforms } from './device-pixels.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { transformParagraphs } from './text-transform-samples.mjs';

const name = 'root-html-font-shorthand';
const fixture = 'tests/fixtures/css/c16/' + name;
const references = 'tests/fixtures/css/references/';
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(references + name + '.json'));

test('안내문의 글꼴을 줄임 속성으로 키우면 Chrome에서 버튼이 내려간다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 7);
  const moved = chrome.initial.map(({ box }, i) => Math.round(chrome.changed[i].box[1] - box[1]));
  assert.deepEqual(moved, [0, 0, 0, 0, 10, 10, 43]);
});

test('대소문자를 바꾼 문단이 생성기의 결과와 같다', () => {
  const reference = JSON.parse(read(references + 'text-transform.json'));
  assert.match(reference.agent, /Chrome\/159\./);
  assert.deepEqual(reference.cases.map(({ html }) => html), transformParagraphs());
});

/** 글이 있는 줄의 `[왼쪽, 위, 오른쪽, 아래]`와 그 줄의 바탕색. 단위는 CSS px이다. */
function textLines(body) {
  const lines = [[16, 16, 36.4], [16, 52.4, 20], [32, 96.4, body], [32, 96.4 + body, 24], [32, 120.4 + body, body]];
  const bottom = 120.4 + 2 * body + 12;
  return { lines: lines.map(([x, y, height]) => [x, y, x < 32 ? 344 : 328, y + height]), article: [16, 84.4, 344, bottom, 16], button: [16, bottom + 12, 128.44, bottom + 52, 10] };
}

// iOS 시뮬레이터에서는 아직 확인하지 못했다.
const confirmed = ['android'];
for (const platform of confirmed) {
  test(platform + ' · 글과 상자가 같은 배율의 Chrome과 같은 자리에 놓인다', () => {
    const { scale, origin } = platforms[platform];
    for (const state of ['initial', 'changed']) {
      const screens = loadScreens(proof, platform, state);
      const { lines, article, button } = textLines(state === 'initial' ? 24 : 28.8);
      const inside = ([left, top, right, bottom]) => [left + 12, top + 6, right - 12, bottom - 6];
      const { compared, different } = differentPixels(screens, platform, [0, 0, 360, button[3] + 1], [...lines, inside(button)], 3);
      const onCurve = ([x, y]) => [article, button].some(([left, top, right, bottom, radius]) =>
        Math.min(x + 1 - left * scale, right * scale - x) <= radius * scale + 1 && Math.min(y + 1 - top * scale, bottom * scale - y) <= radius * scale + 1);
      assert.deepEqual(different.filter(pixel => !onCurve(pixel)).slice(0, 5), [], state);
      assert.ok(different.length < 600 && compared > 200_000, [different.length, compared].join(' '));
      // 대소문자가 다르면 글이 끝나는 자리가 달라진다.
      const ink = (image, top, [left, y0, right, y1]) => {
        const background = image.getPixel(Math.round(right * scale) - 2, top + Math.round((y0 + y1) / 2 * scale))[1];
        const columns = Array.from({ length: Math.round((right - left) * scale) - 2 }, (_, i) => Math.round(left * scale) + i)
          .filter(x => Array.from({ length: Math.floor((y1 - y0) * scale) }, (_, i) => top + Math.ceil(y0 * scale) + i)
            .some(y => Math.abs(image.getPixel(x, y)[1] - background) > 90));
        return [columns[0], columns.at(-1)];
      };
      // 기울인 줄은 글꼴이 다르다. Android에는 기울임 글꼴이 따로 있고 비교용 글꼴은 글자를 기울여 그린다.
      for (const line of lines.filter((_, i) => i !== 3)) {
        const [actual, expected] = [ink(screens.device, origin, line), ink(screens.chrome, 0, line)];
        assert.ok(actual.every((x, i) => Math.abs(x - expected[i]) <= 1), [state, line, actual, expected].join(' '));
      }
    }
  });
}

checkMobileRuns({ name, chrome, boxes: 10, texts: 7, images: 0, folder: 'c16', platforms: confirmed });
