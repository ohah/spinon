// 모바일에서 그리는 문서의 상자와, 글자에 긋는 선이 덮는 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { verifyBoxes } from './box-baseline-browser.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { measurePixelRows } from './pixel-rows-browser.mjs';
import { brokenContents, decorationContents, decorationSamples, decorationTrees } from './text-decoration-samples.mjs';

verifyBoxes('root-html-text-decoration', [], { folder: 'c15', texts: true, scene: 'body *:not(main)', monospace: true, rules: [], tables: {} });

const trees = Object.fromEntries(decorationTrees().map((html, i) => ['tree' + i, html]));
const { samples, ...tables } = decorationSamples(decorationContents(), trees, brokenContents());
const contents = { ...decorationContents(), ...trees, ...brokenContents() };

// 겹친 요소의 선은 서로 가린다. 깊이가 같은 선만 검게 남기고 세 번 찍는다.
const depths = [0, 1, 2];
const layers = depths.map(depth => '*{color:transparent !important;background:none !important}'
  + depths.map(other => '.d' + other + '{text-decoration-color:' + (other === depth ? '#000' : 'transparent') + ' !important}').join(''));
const card = ({ content, font, flow, align, direction, size }) => [
  [tables.fonts[font], tables.flows[flow], tables.aligns[align], tables.directions[direction], tables.sizes[size]].filter(Boolean).join(';'),
  contents[content],
];
const { agent, results } = measurePixelRows(samples.map(card), layers);
const input = {
  agent,
  ...Object.fromEntries(['Ahem.ttf', 'Roboto-Variable.ttf', 'c15-3/NotoSansKR-VF.ttf']
    .map(path => [path, sha(read('tests/fixtures/resources/c15/' + path))])),
  contents, ...tables,
};
const cases = samples.map((sample, i) => ({ ...sample, lines: results[i] }));
const [capture] = process.argv.slice(2);
const reference = 'tests/fixtures/css/references/text-decoration-lines';
if (capture) {
  writeFileSync(join(capture, 'text-decoration-lines.json'), JSON.stringify(input, null, 2) + '\n');
  writeFileSync(join(capture, 'text-decoration-lines-cases.json'), '[\n' + cases.map(v => '  ' + JSON.stringify(v)).join(',\n') + '\n]\n');
} else {
  assert.deepEqual(input, JSON.parse(read(reference + '.json')));
  assert.deepEqual(cases, JSON.parse(read(reference + '-cases.json')));
}
console.log('Chrome 159 · 글자에 그은 선', cases.length, '개 조건');
