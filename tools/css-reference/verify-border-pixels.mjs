// 테두리가 칠하는 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { borderCard, borderSamples, borderScales, borderWidths, cell, edgeBoxes } from './border-samples.mjs';
import { measureBorderWidths, measureBoxEdges, measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';

const samples = borderSamples();
const { agent, results } = measureBoxPixels(samples.map(borderCard), cell);
const cases = samples.map((sample, i) => ({ ...sample, pixels: results[i] }));
const boxes = edgeBoxes();
const widths = borderScales.map(scale => ({ scale, pixels: measureBorderWidths(borderWidths, scale) }));
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell)
  + ',"borderWidths":' + JSON.stringify(borderWidths) + ',"widths":' + JSON.stringify(widths) + ',"boxes":' + JSON.stringify(boxes) + ',"edges":' + JSON.stringify(measureBoxEdges(boxes)) + ',"cases":[\n'
  + cases.map(item => '  ' + JSON.stringify(item)).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'border-pixels.json'), text);
else assert.equal(text, read('tests/fixtures/css/references/border-pixels.json').toString());
console.log('Chrome 159 · 테두리의 픽셀', cases.length, '개 조건');
