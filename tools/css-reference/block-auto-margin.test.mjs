import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { flexTrees } from './flex-tree-samples.mjs';
import { checkMobileRuns } from './intrinsic-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { compareSolidColors } from './surface-colors.mjs';

const name = 'block-auto-margin';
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

test('여백, 크기와 부모 배치마다 Chrome 기준이 있다', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.equal(chrome.initial.length, 45);
  const box = (state, ...indices) => indices.map(i => chrome[state][i].box);
  // 가운데에 있던 첫 카드와 안쪽 상자가 오른쪽으로 92px 가고, 다른 상자는 그대로다.
  assert.deepEqual(box('initial', 1, 2), [[108, 16, 120, 28], [143, 22, 50, 16]]);
  assert.deepEqual(box('changed', 1, 2), [[200, 16, 120, 28], [235, 22, 50, 16]]);
  assert.deepEqual(chrome.changed.toSpliced(1, 2).map(item => item.box), chrome.initial.toSpliced(1, 2).map(item => item.box));
  // 부모보다 넓은 카드는 왼쪽 변에 맞추고, 음수 여백은 부모의 오른쪽으로 8px 나간다.
  assert.deepEqual(box('initial', 12, 17), [[16, 190, 140, 28], [228, 262, 100, 12]]);
  // 카드는 안쪽 상자의 백분율 여백을 0으로 보고 80px이 되고, 상자는 내용 너비 60px의 10%만큼 밀린다.
  assert.deepEqual(box('initial', 41, 42), [[160.75, 546, 80, 47], [176.75, 552, 60, 16]]);

  const samples = JSON.parse(read(reference + '-cases.json'));
  assert.equal(samples.length, 2965);
  const matrix = samples.filter(s => !s.content.startsWith('tree'));
  // 여백, 크기와 부모 배치는 모든 조합을 한 번씩 비교한다.
  const { margins, sizes, layouts } = chrome;
  const combinations = Object.keys(margins).flatMap(margin => Object.keys(sizes)
    .flatMap(size => Object.keys(layouts).map(layout => [margin, size, layout].join('/'))));
  assert.deepEqual(matrix.map(s => [s.margin, s.size, s.layout].join('/')).sort(), combinations.sort());
  for (const [field, table] of [['kind', 'kinds'], ['content', 'contents']]) {
    assert.deepEqual(new Set(samples.map(s => s[field])), new Set(Object.keys(chrome[table])));
  }
  assert.deepEqual(new Set(samples.map(s => s.tag)), new Set(['div', 'button']));
  // 같은 시드로 만든 무작위 문서가 저장한 문서와 같다.
  const png = chrome.contents.image.match(/src="([^"]+)"/)[1];
  const trees = Object.keys(chrome.contents).filter(content => content.startsWith('tree'));
  assert.deepEqual(trees.map(tree => chrome.contents[tree]), flexTrees(400, png, 20261224, true));
});

for (const platform of ['android', 'ios']) {
  test(platform + ' · 카드와 안쪽 상자의 위치가 Chrome과 같다', () => {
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

// 측정한 상자 45개에 html, body, main과 이미지가 더해진다.
checkMobileRuns({ name, chrome, boxes: 49, texts: 1, images: 1 });
