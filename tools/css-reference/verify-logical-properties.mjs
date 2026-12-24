// 논리 속성으로 크기와 여백, 테두리를 정한 상자의 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cell, logicalCards, scales, styleSheet } from './logical-property-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const cards = logicalCards();
const [capture] = process.argv.slice(2);
for (const scale of scales) {
  const { agent, results } = measureBoxPixels(cards, cell, font + styleSheet, scale);
  const text = '{"agent":' + JSON.stringify(agent) + ',"scale":' + scale + ',"cell":' + JSON.stringify(cell) + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
    + cards.map((html, i) => '  ' + JSON.stringify({ html, pixels: results[i] })).join(',\n') + '\n]}\n';
  const name = 'logical-properties-' + scale + '.json';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 논리 속성을 쓴 상자', cards.length, '개 · 배율', scales.join(', '));
