import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { gridTrees } from './grid-tree-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors } from './surface-colors.mjs';

const name = 'root-html-grid';
const fixture = 'tests/fixtures/css/c11/' + name;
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

test('열과 행, 배치마다 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 43);
  const box = (state, ...indices) => indices.map(i => chrome[state][i].box);
  // 첫 사진이 두 열을 차지하면 뒤의 사진은 한 칸씩 밀리고 넷째 사진은 다음 줄로 간다.
  assert.deepEqual(box('initial', 1, 2, 4), [[16, 16, 70, 40], [94, 16, 70, 40], [250, 16, 70, 40]]);
  assert.deepEqual(box('changed', 1, 2, 4), [[16, 16, 148, 40], [172, 16, 70, 40], [16, 64, 70, 40]]);
  assert.deepEqual(chrome.changed.toSpliced(1, 5).map(item => item.box), chrome.initial.toSpliced(1, 5).map(item => item.box));
  // 이름 붙인 영역은 고정, 유연, 내용 너비의 열로 나뉘고 옆 칸은 두 행을 차지한다.
  assert.deepEqual(box('initial', 8, 9, 10), [[16, 140, 56, 88], [76, 140, 200, 68], [280, 140, 40, 68]]);
  // 빈칸을 채우는 배치에서는 문서 순서가 늦은 상자가 첫 줄의 남은 칸에 들어간다.
  assert.deepEqual(box('initial', 34, 36), [[221.328, 436, 47.328, 16], [272.656, 436, 47.328, 16]]);

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2528);
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  // 열, 행과 Grid의 설정은 모든 조합을 한 번씩 비교한다.
  const { columns, rows, grids } = chrome;
  const combinations = Object.keys(columns).flatMap(column => Object.keys(rows)
    .flatMap(row => Object.keys(grids).map(grid => [column, row, grid].join('/'))));
  assert.deepEqual(matrix.map(s => [s.columns, s.rows, s.grid].join('/')).sort(), combinations.sort());
  assert.deepEqual(new Set(samples.map(s => s.content)), new Set(Object.keys(chrome.contents)));
  assert.deepEqual(new Set(samples.map(s => s.layout)), new Set(Object.keys(chrome.layouts)));
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = chrome.contents.images.match(/src="([^"]+)"/)[1];
  const trees = Object.keys(chrome.contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => chrome.contents[tree]), gridTrees(800, png, 20261225));
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · Grid 항목의 위치가 Chrome과 같다', () => {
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

// 측정한 상자 43개에 html, body, main과 이미지가 더해진다.
checkMobileRuns({ name, chrome, boxes: 47, texts: 1, images: 1, folder: 'c11' });
