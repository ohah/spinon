// 줄 안의 요소를 옮기거나 반투명하게 한 문서의 픽셀을 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, inlineRelativePages, inlineRelativeStyle, scale } from './inline-relative-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = inlineRelativePages(seed ? { seed: Number(seed) } : {});
const style = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}' + inlineRelativeStyle;

const step = 8;
for (const at of [1, scale]) {
  const name = 'inline-relative-pages' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(pages.map(({ html }) => ({ html, scroll: [0, 0] })), { style, cell, at, step: at === 1 ? step : 0, blocks: at === 1 });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + (at === 1 ? ',"step":' + step : '') + ',"style":' + JSON.stringify(inlineRelativeStyle) + ',"cases":[\n'
    + states.map(({ pixels, hits, size }, i) => '  ' + JSON.stringify({ html: pages[i].html, ...at === 1 && { size, hits }, pixels })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지');
}
