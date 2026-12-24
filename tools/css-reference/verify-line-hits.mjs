// 글자가 없는 줄의 빈 곳에서 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { cardStyle, cell, lineCards, step } from './line-hit-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const hits = measureHits(lineCards, cell, step, font + cardStyle);
const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(cardStyle) + ',"cases":[\n'
  + lineCards.map((html, i) => '  ' + JSON.stringify({ html, hits: hits[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'line-hits.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/line-hits.json').toString());
console.log('Chrome 159 · 줄의 빈 곳', lineCards.length, '가지 · 점', hits.join('').length, '개');
