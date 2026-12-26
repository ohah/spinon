// 초기화 CSS에 쓰는 규칙을 섞은 문서의 픽셀과 입력을 받는 요소, 마우스 포인터의 모양을 Chrome에서 읽어 기준과 비교한다.
// 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, rulePages, ruleStyle, scale } from './reset-rule-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = rulePages(seed ? { seed: Number(seed) } : {});
const style = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}' + ruleStyle;

const step = 8;
for (const at of [1, scale]) {
  const name = 'reset-rule-pages' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measurePages(pages.map(({ css, html }) => ({ head: '<style>' + css + '</style>', html, scroll: [0, 0] })), { style, cell, at, step: at === 1 ? step : 0, cursors: at === 1, layers: true });
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + (at === 1 ? ',"step":' + step : '') + ',"style":' + JSON.stringify(ruleStyle) + ',"cases":[\n'
    + states.map(({ pixels, hits, cursors }, i) => '  ' + JSON.stringify({ ...pages[i], ...at === 1 && { hits, cursors }, pixels })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지');
}
