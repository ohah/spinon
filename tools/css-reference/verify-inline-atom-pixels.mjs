// 글 사이의 상자가 앞뒤의 글과 겹치는 문서의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { measureHits } from './hit-letters-browser.mjs';
import { alignCardStyle, aligned, atomCards, cardStyle, cell, scale, scaledCards, step, underlineCards, underlineColumn } from './inline-atom-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
/** 배율이 있는 화면에서 밑줄이 덮는 행의 첫 번호와 마지막 번호 */
const underlines = measureBoxPixels(underlineCards, cell, font + cardStyle, scale).results.map((rows, i) => {
  const at = Math.floor(underlineColumn * scale);
  const lines = rows.flatMap(([count, runs]) => {
    let x = 0;
    for (let k = 0; k < runs.length; k += 2) if ((x += runs[k]) > at) return Array(count).fill(runs[k + 1]);
  });
  const covered = lines.flatMap((color, y) => color === '142a46' ? [y] : []);
  assert.equal(covered.length, covered.at(-1) - covered[0] + 1);
  return { html: underlineCards[i], rows: [covered[0], covered.at(-1)] };
});
const [capture] = process.argv.slice(2);
for (const [name, cards, style, extra] of [
  ['inline-atom-pixels', atomCards(), cardStyle, ',"underlines":' + JSON.stringify(underlines)],
  ['vertical-align-pixels', aligned.cards(), alignCardStyle, ''],
]) {
  const { agent, results } = measureBoxPixels(cards, cell, font + style);
  const hits = measureHits(cards, cell, step, font + style, true, true);
  const scaled = scaledCards(cards);
  const phone = measureBoxPixels(scaled, cell, font + style, scale);
  const file = (extra, cases) => '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + extra + ',"style":' + JSON.stringify(style) + ',"cases":[\n' + cases.map(item => '  ' + JSON.stringify(item)).join(',\n') + '\n]}\n';
  for (const [suffix, text] of Object.entries({
    '.json': file(',"step":' + step, cards.map((html, i) => ({ html, hits: hits[i], pixels: results[i] }))),
    '-2.625.json': file(',"scale":' + scale + extra, scaled.map((html, i) => ({ html, pixels: phone.results[i] }))),
  })) {
    if (capture) writeFileSync(join(capture, name + suffix), text);
    else assert.ok(text === read('tests/fixtures/css/references/' + name + suffix).toString(), name + suffix);
  }
  console.log('Chrome 159 ·', name, '· 겹친 카드', cards.length, '가지 · 점', hits.join('').length, '개 · 배율', scale, scaled.length, '가지');
}
