// 배율이 2.625와 3인 화면에서 글자와 배경, 선이 덮는 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { atScale, measureBoxPixels } from './box-pixels-browser.mjs';
import { card, cards, cell, hitSizes, samples, scales, styleSheet, tables } from './device-text-samples.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';
import { measurePixelRows } from './pixel-rows-browser.mjs';

const ahem = read('tests/fixtures/resources/c15/Ahem.ttf');
const lines = (head, name, items) => JSON.stringify(head, null, 2).replace(/\n}$/, ',\n  "' + name + '": [\n')
  + items.map(item => '    ' + JSON.stringify(item)).join(',\n') + '\n  ]\n}\n';

/** 줄보다 큰 글자가 입력을 받는 위쪽과 아래쪽 끝을 상자의 위쪽에서부터 픽셀로 잰다. */
function measureHits(font, scale) {
  const session = 'spinon-hits-' + process.pid + '-' + String(scale).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...atScale(scale), ...args], { encoding: 'utf8', timeout: 60_000 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-hits-'));
  const path = join(temp, 'scene.html');
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>' + font + 'body{margin:0;font-family:Ahem}p{margin:0;padding:40px 0;height:0;line-height:0}</style>'
      + hitSizes.map(size => '<p style="font-size:' + size + 'px"><span>X</span></p>').join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', '360', String(80 * hitSizes.length), String(scale));
    return JSON.parse(JSON.parse(call('eval', 'document.fonts.load("16px Ahem").then(()=>JSON.stringify([...document.querySelectorAll("span")].map((span,i)=>{'
      + 'const hits=[];for(let step=0;step<8*80;step++)if(document.elementFromPoint(3,80*i+step/8+1/16)===span)hits.push(step/8);'
      + 'return [hits[0],hits.at(-1)+1/8].map(y=>Math.round((y-40)*devicePixelRatio))})))')));
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const rows = scales.map(scale => {
  const cases = samples.filter(sample => sample.scale === scale);
  const { agent, results } = measurePixelRows(cases.map(card), ['button{background:none}'], { solid: 0.6, scale });
  return { agent, cases: cases.map((sample, i) => ({ ...sample, rows: results[i][0] })) };
});
const agent = rows[0].agent;
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + ahem.toString('base64') + ')}';
const outputs = {
  'device-line-positions.json': lines({ agent, fontSha256: sha(ahem), ...tables, hits: scales.map(scale => ({ scale, sizes: hitSizes, edges: measureHits(font, scale) })) }, 'cases', rows.flatMap(({ cases }) => cases)),
  ...Object.fromEntries(scales.map(scale => {
    const { results } = measureBoxPixels(cards, cell, font + styleSheet, scale);
    return ['device-text-pixels-' + scale + '.json', lines({ agent, scale, cell, style: styleSheet }, 'cases', cards.map((html, i) => ({ html, pixels: results[i] })))];
  })),
};
const [capture] = process.argv.slice(2);
for (const [name, text] of Object.entries(outputs)) {
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 배율', scales.join(', '), '· 줄', samples.length, '개 조건 · 그림', cards.length * scales.length, '개');
