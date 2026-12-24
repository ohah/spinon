// 반투명한 묶음의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { measurePages } from './colors-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { source } from './rounded-clip-samples.mjs';
import { cell, opacityCards, pages, step, styleSheet } from './opacity-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const cards = opacityCards(source);
const { agent, results } = measureBoxPixels(cards, cell, font + styleSheet);
const hits = measureHits(cards, cell, step, font + styleSheet, true);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(styleSheet) + ',"pages":' + JSON.stringify(pages) + ',"canvases":' + JSON.stringify(measurePages(pages)) + ',"cases":[\n'
  + cards.map((html, i) => '  ' + JSON.stringify({ html, hits: hits[i], pixels: results[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'opacity.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/opacity.json').toString());
console.log('Chrome 159 · 반투명한 묶음', cards.length, '가지 · 점', hits.join('').length, '개');
