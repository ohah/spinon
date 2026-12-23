// 둥근 상자가 자른 자식과 글자, 그림의 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureClipHits } from './corner-hits-browser.mjs';
import { cell, clipCards, clipHitSamples, styleSheet } from './rounded-clip-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const { agent, results } = measureBoxPixels(clipCards, cell, font + styleSheet);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + clipCards.map((html, i) => '  ' + JSON.stringify({ html, pixels: results[i] })).join(',\n') + '\n]}\n';
const samples = clipHitSamples();
const hits = measureClipHits(samples);
const hitText = '{"agent":' + JSON.stringify(agent) + ',"cases":[\n'
  + samples.map((sample, i) => '  ' + JSON.stringify({ ...sample, hits: hits[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, content] of [['rounded-clip-pixels.json', text], ['rounded-clip-hits.json', hitText]]) {
  if (capture) writeFileSync(join(capture, name), content);
  else assert.ok(content === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 둥글게 자른 상자', clipCards.length, '개 · 점', samples.length * samples[0].points.length, '개');
