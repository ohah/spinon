// 둥근 모서리가 칠하는 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { measureCornerHits } from './corner-hits-browser.mjs';
import { cell, cornerCard, cornerSamples, hitSamples, styleCards, styleCell, styleSheet } from './corner-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

const samples = cornerSamples();
const { agent, results } = measureBoxPixels(samples.map(cornerCard), cell);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"cases":[\n'
  + samples.map((sample, i) => '  ' + JSON.stringify({ ...sample, pixels: results[i] })).join(',\n') + '\n]}\n';
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const styled = measureBoxPixels(styleCards, styleCell, font + styleSheet).results;
const styleText = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(styleCell) + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + styleCards.map((html, i) => '  ' + JSON.stringify({ html, pixels: styled[i] })).join(',\n') + '\n]}\n';
const hits = hitSamples();
const measured = measureCornerHits(hits);
const hitText = '{"agent":' + JSON.stringify(agent) + ',"cases":[\n'
  + hits.map((sample, i) => '  ' + JSON.stringify({ ...sample, hits: measured[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, content] of [['corner-pixels.json', text], ['corner-style-pixels.json', styleText], ['corner-hits.json', hitText]]) {
  if (capture) writeFileSync(join(capture, name), content);
  else assert.ok(content === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 둥근 모서리의 픽셀', samples.length, '개 상자 ·', styleCards.length, '개 스타일 ·', hits.length * hits[0].points.length, '개 점');
