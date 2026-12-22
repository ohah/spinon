import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { flexTrees } from './flex-tree-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors } from './surface-colors.mjs';

const name = 'flex-container-size';
const fixture = 'tests/fixtures/css/c14/' + name;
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

test('컨테이너의 종류, 크기, 부모 배치와 내용마다 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 42);
  const box = (state, ...indices) => indices.map(i => chrome[state][i].box);
  // 최대 높이가 늘면 두 줄로 나뉜 세로 항목이 한 줄이 되고, 카드는 좁아지고 높아진다.
  assert.deepEqual(box('initial', 1, 4, 5), [[16, 16, 120, 66], [70, 22, 56, 26], [148, 16, 30, 24]]);
  assert.deepEqual(box('changed', 1, 4, 5), [[16, 16, 76, 96], [26, 80, 56, 26], [104, 16, 30, 24]]);
  // 지정한 너비 4px는 안쪽 여백과 테두리를 더한 20px보다 좁아지지 않는다.
  assert.deepEqual(box('initial', 6), [[16, 98, 20, 24]]);
  // 뒤의 행은 첫 행이 높아진 30px만큼 내려간다.
  assert.deepEqual(chrome.changed.slice(6).map(({ box: [x, y, ...size] }) => [x, y - 30, ...size]),
    chrome.initial.slice(6).map(item => item.box));

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2260);
  const key = s => [s.tag, s.kind, s.content, s.size, s.layout].join('/');
  assert.equal(new Set(samples.map(key)).size, samples.length);
  for (const [field, table] of [['kind', 'kinds'], ['content', 'contents'], ['size', 'sizes'], ['layout', 'layouts']]) {
    assert.deepEqual(new Set(samples.map(s => s[field])), new Set(Object.keys(chrome[table])));
  }
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  // 규칙 표의 내용은 종류와 크기의 모든 조합에서 비교한다.
  const combinations = new Set(matrix.map(s => [s.content, s.kind, s.size].join('/')));
  for (const content of ['text', 'items', 'image', 'nested', 'empty']) {
    for (const kind of Object.keys(chrome.kinds)) {
      for (const size of Object.keys(chrome.sizes)) assert.ok(combinations.has([content, kind, size].join('/')));
    }
  }
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = chrome.contents.stretched.match(/src="([^"]+)"/)[1];
  const trees = Object.keys(chrome.contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => chrome.contents[tree]), flexTrees(400, png, 20261223));
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 카드의 크기, 줄과 항목의 위치가 Chrome과 같다', () => {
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

// 요소 42개에 html, body와 main이 더해진다.
checkMobileRuns({ name, chrome, boxes: 45, texts: 2 });
