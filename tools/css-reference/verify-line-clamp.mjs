// `-webkit-line-clamp`로 줄 수를 정한 카드의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { allCards, cardStyle, cell, scale, scaledCards, step } from './line-clamp-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const cards = allCards();
const scaled = scaledCards(cards);
const { agent, results } = measureBoxPixels(cards, cell, font + cardStyle);
// Chrome은 숨긴 문단에 놓은 보이지 않는 줄임표도 앞에 있는 글자가 보이면 입력을 받게 한다. 이 카드의 입력은 비교하지 않는다.
const hits = measureHits(cards, cell, step, font + cardStyle, true, true).map((letters, i) => cards[i].includes('visibility:hidden') ? '?'.repeat(letters.length) : letters);
const phone = measureBoxPixels(scaled, cell, font + cardStyle, scale);
const file = (extra, cases) => '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + extra + ',"style":' + JSON.stringify(cardStyle) + ',"cases":[\n' + cases.map(item => '  ' + JSON.stringify(item)).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, text] of Object.entries({
  'line-clamp.json': file(',"step":' + step, cards.map((html, i) => ({ html, hits: hits[i], pixels: results[i] }))),
  'line-clamp-2.625.json': file(',"scale":' + scale, scaled.map((html, i) => ({ html, pixels: phone.results[i] }))),
})) {
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 줄 수를 정한 카드', cards.length, '가지 · 점', hits.join('').length, '개 · 배율', scale, scaled.length, '가지');
