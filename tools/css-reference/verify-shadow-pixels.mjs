// 상자의 그림자가 칠하는 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cell, shadowCards, step, styleSheet } from './shadow-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const { agent, results } = measureBoxPixels(shadowCards, cell, font + styleSheet);
/** 일정한 간격으로 읽은 픽셀의 색을 이어 붙인다. */
const sampled = rows => rows.flatMap(([count, runs]) => {
  const line = runs.flatMap((value, i) => i % 2 ? Array(runs[i - 1]).fill(value) : []);
  return Array(count).fill(line);
}).filter((_, y) => y % step === 1).map(line => line.filter((_, x) => x % step === 1).join('')).join('');
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + shadowCards.map((html, i) => '  ' + JSON.stringify({ html, pixels: sampled(results[i]) })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'shadow-pixels.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/shadow-pixels.json').toString());
console.log('Chrome 159 · 그림자', shadowCards.length, '개');
