// 스크롤 상자를 움직인 화면의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, scale, scrolledBoxes, scrolledStyle, step } from './scroll-box-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = scrolledBoxes(seed ? { seed: Number(seed) } : {});
const style = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}' + scrolledStyle;

for (const at of [1, scale]) {
  const name = 'scrolled-boxes' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(pages, { style, cell, at, step });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + ',"step":' + step + ',"style":' + JSON.stringify(scrolledStyle) + ',"cases":[\n'
    + states.map(({ at: scroll, boxes, hits, pixels }, i) => '  ' + JSON.stringify({ html: pages[i].html, scroll, boxes, ...at === 1 && { hits }, pixels })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지 · 움직인 상자', states.flatMap(({ boxes }) => boxes).filter(([x, y]) => x || y).length, '개');
}
