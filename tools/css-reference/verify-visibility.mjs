// 숨긴 요소가 섞인 문서의 픽셀과, 점마다 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { cell, step, styleSheet, visibilityCards } from './visibility-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

const { agent, results } = measureBoxPixels(visibilityCards, cell, font + styleSheet);
const hits = measureHits(visibilityCards, cell, step, font + styleSheet);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + visibilityCards.map((html, i) => '  ' + JSON.stringify({ html, hits: hits[i], pixels: results[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'visibility.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/visibility.json').toString());
console.log('Chrome 159 · 숨긴 요소', visibilityCards.length, '가지 · 점', hits.join('').length, '개');
