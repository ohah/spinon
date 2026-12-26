// 글자로 배경을 오려 낸 문서의 픽셀을 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, clipTextPages, clipTextStyle, scale, scrolledPages, step } from './clip-text-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = clipTextPages(seed ? { seed: Number(seed) } : {});
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

for (const at of [1, scale]) {
  const name = 'clip-text-pages' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(pages.map(({ html }) => ({ html, scroll: [0, 0] })), { style: font + clipTextStyle, cell, at, layers: true, step: at === 1 ? step : 0, sizes: at === 1 });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + (at === 1 ? ',"step":' + step : '') + ',"style":' + JSON.stringify(clipTextStyle) + ',"cases":[\n'
    + states.map(({ pixels, hits, size }, i) => '  ' + JSON.stringify({ html: pages[i].html, ...at === 1 && { size, hits }, pixels })).join(',\n') + '\n]}\n';
  keep(name, text);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지');
}

const scrolled = scrolledPages();
for (const at of [1, scale]) {
  const name = 'clip-text-scrolled' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(scrolled, { style: font + clipTextStyle, cell, at, layers: true, step });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + ',"step":' + step + ',"style":' + JSON.stringify(clipTextStyle) + ',"cases":[\n'
    + states.map(({ at: scroll, boxes = [], hits, pixels }, i) => '  ' + JSON.stringify({ html: scrolled[i].html, scroll, boxes, ...at === 1 && { hits }, pixels })).join(',\n') + '\n]}\n';
  keep(name, text);
  console.log('Chrome 159 · 배율', at, '· 스크롤한 문서', states.length, '가지');
}

function keep(name, text) {
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
}
