// 줄 높이와 상자의 자리에 소수점이 있을 때 Chrome이 글자를 그리는 픽셀을 잰다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read, sha } from './flex-grid-width-checks.mjs';
import { card, samples, tables } from './line-position-samples.mjs';
import { measurePixelRows } from './pixel-rows-browser.mjs';

const reference = 'tests/fixtures/css/references/root-html-line-positions.json';
const { agent, results } = measurePixelRows(samples.map(card), ['button{background:none}'], { solid: true });
const output = {
  agent, fontSha256: sha(read('tests/fixtures/resources/c15/Ahem.ttf')), ...tables,
  cases: samples.map((sample, i) => ({ ...sample, rows: results[i][0] })),
};
if (process.argv[2]) {
  const { cases, ...head } = output;
  writeFileSync(join(process.argv[2], 'root-html-line-positions.json'), JSON.stringify(head, null, 2).replace(/\n}$/, ',\n  "cases": [\n')
    + cases.map(item => '    ' + JSON.stringify(item)).join(',\n') + '\n  ]\n}\n');
} else {
  assert.deepEqual(output, JSON.parse(read(reference)));
}
console.log('Chrome 159 · 글자가 덮은 픽셀', samples.length, '개 조건');
