// 아우트라인이 칠하는 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cardStyle, cell, outlineCards, scale, useCards } from './outline-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const [capture, seed] = process.argv.slice(2);
const [shapes, orders, lines] = outlineCards(seed ? { seed: Number(seed) } : {});
const file = (agent, extra, cards, results) => '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + extra + ',"style":' + JSON.stringify(cardStyle) + ',"cases":[\n'
  + cards.map((html, i) => '  ' + JSON.stringify({ html, pixels: results[i] })).join(',\n') + '\n]}\n';
for (const [name, cards, at] of [['outline-shapes', shapes, 1], ['outline-shapes-2.625', shapes.slice(0, 120), scale], ['outline-orders', orders, 1], ['outline-lines', lines, 1], ['outline-lines-2.625', lines.slice(0, 80), scale], ['outline-uses', useCards, 1], ['outline-uses-2.625', useCards, scale]]) {
  const { agent, results } = measureBoxPixels(cards, cell, font + cardStyle, at);
  const text = file(agent, at === 1 ? '' : ',"scale":' + at, cards, results);
  if (capture) writeFileSync(join(capture, name + '.json'), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name + '.json').toString(), name);
  console.log('Chrome 159 ·', name, cards.length, '가지');
}
