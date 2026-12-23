// 배경과 글자, 테두리, 밑줄에 칠한 색과 페이지의 배경을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { verifyBoxes } from './box-baseline-browser.mjs';
import { bases, colors, pages, textColor } from './color-samples.mjs';
import { measureColors } from './colors-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';

verifyBoxes('root-html-colors', [], { folder: 'c19', texts: true, scene: 'body *:not(main)', monospace: true, rules: [], tables: {} });

const { agent, painted, canvases } = measureColors(colors, bases, textColor, pages);
const reference = { agent, textColor, bases, colors, painted, pages, canvases };
const text = '{\n' + Object.entries(reference).map(([key, value]) => '  ' + JSON.stringify(key) + ': ' + JSON.stringify(value)).join(',\n') + '\n}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'painted-colors.json'), text);
else assert.equal(text, read('tests/fixtures/css/references/painted-colors.json').toString());
console.log('Chrome 159 · 칠한 색', colors.length * bases.length * Object.keys(painted).length, '개 · 페이지의 배경', pages.length, '개');
