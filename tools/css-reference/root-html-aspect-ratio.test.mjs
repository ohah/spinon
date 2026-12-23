import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { ratioTrees } from './ratio-tree-samples.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors } from './surface-colors.mjs';

const name = 'root-html-aspect-ratio';
const fixture = 'tests/fixtures/css/c07/' + name;
const reference = 'tests/fixtures/css/references/' + name;
const proof = 'spec/internal/evidence/' + name + '/';
const chrome = JSON.parse(read(reference + '.json'));
const states = ['initial', 'changed'];
const solid = ['#edf2f7', '#ffffff', '#244878', '#a7d6ff', '#90dbc7', '#ffad52'];
const surfaces = Object.fromEntries(states.map(state => {
  const image = decodeRgbaPng(read(proof + 'chrome-' + state + '.png'));
  assert.deepEqual([image.width, image.height], [360, 780]);
  const color = (x, y) => '#' + [...image.getPixel(x, y)].slice(0, 3)
    .map(value => value.toString(16).padStart(2, '0')).join('');
  // 마지막 막대까지 비교한다. 그 아래의 본문 글자는 앱마다 글꼴이 다르다.
  const bottom = Math.round(chrome[state].at(-1).box[1] + chrome[state].at(-1).box[3]);
  return [state, Array.from({ length: bottom + 2 }, (_, y) => Array.from({ length: 360 }, (_, x) => color(x, y)))];
}));

test('비율과 크기, 부모 배치마다 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 34);
  const box = (state, ...indices) => indices.map(i => chrome[state][i].box);
  // 첫 상자의 높이가 81px에서 108px로 늘고 둘째 줄부터 모든 상자가 27px 내려간다.
  assert.deepEqual(box('initial', 1, 5), [[16, 16, 144, 81], [16, 109, 70, 70]]);
  assert.deepEqual(box('changed', 1, 5), [[16, 16, 144, 108], [16, 136, 70, 70]]);
  const moved = chrome.initial.slice(4).map(({ box: [x, y, width, height] }) => [x, y + 27, width, height]);
  assert.deepEqual(chrome.changed.slice(4).map(item => item.box), moved);
  // 내용이 더 높으면 늘어나고, 넘친 내용을 숨기면 비율로 구한 높이를 지킨다.
  assert.deepEqual(box('initial', 17, 19), [[16, 321, 72, 36], [96, 321, 72, 24]]);
  // `auto`를 함께 쓰면 안쪽 여백을 뺀 내용 상자에 비율을 적용한다.
  assert.deepEqual(box('initial', 24, 26), [[16, 389, 80, 40], [104, 389, 80, 48]]);

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2600);
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  // 비율, 크기와 부모 배치는 모든 조합을 한 번씩 비교한다.
  const { ratios, sizes, layouts } = chrome;
  const combinations = Object.keys(ratios).flatMap(ratio => Object.keys(sizes)
    .flatMap(size => Object.keys(layouts).map(layout => [ratio, size, layout].join('/'))));
  assert.deepEqual(matrix.map(s => [s.ratio, s.size, s.layout].join('/')).sort(), combinations.sort());
  assert.deepEqual(new Set(samples.map(s => s.content)), new Set(Object.keys(chrome.contents)));
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = chrome.contents.image.match(/src="([^"]+)"/)[1];
  const trees = Object.keys(chrome.contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => chrome.contents[tree]), ratioTrees(png));
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 비율로 정한 상자의 위치가 Chrome과 같다', () => {
    const android = platform === 'android';
    for (const state of states) {
      const path = proof + state + '/' + platform;
      const report = JSON.parse(read(path + '.json'));
      const png = read(path + '.png');
      assert.equal(report.captureSha256, sha(png));
      assert.equal(report.scale, android ? 2.625 : 3);
      assert.deepEqual(report.origin, [0, android ? 128 : 186]);
      const image = decodeRgbaPng(png);
      assert.deepEqual([image.width, image.height], report.screen);
      const compared = compareSolidColors(surfaces[state], solid, image, report.scale, report.origin[1], state);
      assert.ok(compared > 100_000, state + ' ' + compared);
    }
  });
}

// 측정한 상자 34개에 html, body, main과 이미지 두 개가 더해진다.
checkMobileRuns({ name, chrome, boxes: 39, texts: 1, images: 2, folder: 'c07' });
