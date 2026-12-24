// 절대 위치 상자의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { source } from './rounded-clip-samples.mjs';
import { absoluteCards, cell, elementCards, scale, scaledCount, step, styleSheet } from './absolute-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const cards = [...absoluteCards(), ...elementCards(source)];
const { agent, results } = measureBoxPixels(cards, cell, font + styleSheet);
const hits = measureHits(cards, cell, step, font + styleSheet, true);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + cards.map((html, i) => '  ' + JSON.stringify({ html, hits: hits[i], pixels: results[i] })).join(',\n') + '\n]}\n';
// 휴대전화의 배율에서도 같은 문서의 일부를 비교한다.
const scaledCards = cards.slice(0, scaledCount);
const scaled = measureBoxPixels(scaledCards, cell, font + styleSheet, scale);
const scaledText = '{"agent":' + JSON.stringify(scaled.agent) + ',"scale":' + scale + ',"cell":' + JSON.stringify(cell) + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + scaledCards.map((html, i) => '  ' + JSON.stringify({ html, pixels: scaled.results[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, content] of [['absolute.json', text], ['absolute-' + scale + '.json', scaledText]]) {
  if (capture) writeFileSync(join(capture, name), content);
  else assert.ok(content === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 절대 위치 상자', cards.length, '가지 · 점', hits.join('').length, '개');
