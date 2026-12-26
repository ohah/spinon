// 초기화 CSS를 그대로 넣은 문서의 픽셀을 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, page, resetPages, resetStyle, scale } from './reset-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = resetPages(seed ? { seed: Number(seed) } : {});
const style = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}' + resetStyle;

for (const at of [1, scale]) {
  const name = 'reset-pages' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(pages.map(item => ({ html: page(item), scroll: [0, 0] })), { style, cell, at, layers: true });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + ',"style":' + JSON.stringify(resetStyle) + ',"cases":[\n'
    + states.map(({ pixels }, i) => '  ' + JSON.stringify({ ...pages[i], pixels })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지');
}
