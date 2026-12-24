// 넘친 줄을 줄임표로 줄인 카드의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { cardStyle, cell, hidesText, scale, scaledCards, shortenedCards, step } from './text-overflow-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const cards = shortenedCards();
const scaled = scaledCards(cards);
const { agent, results } = measureBoxPixels(cards, cell, font + cardStyle);
// Chrome은 숨긴 상자가 층이거나 내용을 자르면 그 안의 보이지 않는 글자에 입력을 준다. 이 카드의 입력은 비교하지 않는다.
const hits = measureHits(cards, cell, step, font + cardStyle, true, true).map((letters, i) => hidesText(cards[i]) ? '?'.repeat(letters.length) : letters);
const phone = measureBoxPixels(scaled, cell, font + cardStyle, scale);
const file = (extra, cases) => '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + extra + ',"style":' + JSON.stringify(cardStyle) + ',"cases":[\n' + cases.map(item => '  ' + JSON.stringify(item)).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, text] of Object.entries({
  'text-overflow.json': file(',"step":' + step, cards.map((html, i) => ({ html, hits: hits[i], pixels: results[i] }))),
  'text-overflow-2.625.json': file(',"scale":' + scale, scaled.map((html, i) => ({ html, pixels: phone.results[i] }))),
})) {
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 줄을 줄인 카드', cards.length, '가지 · 점', hits.join('').length, '개 · 배율', scale, scaled.length, '가지');
