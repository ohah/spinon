// 숨긴 요소가 섞인 문서의 픽셀과, 점마다 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cell, step, styleSheet, visibilityCards } from './visibility-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

/** 칸마다 일정한 간격의 점에서 입력을 받는 요소의 첫 글자를 이어 붙인다. 칸 자신은 `-`이다. */
function measureHits(cards) {
  const session = 'spinon-visible-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-visible-'));
  const path = join(temp, 'scene.html');
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>' + font + styleSheet + 'i{display:block;font-style:normal;overflow:hidden;width:' + cell[0] + 'px;height:' + cell[1] + 'px}</style>'
      + cards.map(html => '<i>' + html + '</i>').join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', '360', String(cards.length * cell[1]), '1');
    return JSON.parse(JSON.parse(call('eval', 'document.fonts.load("16px Ahem").then(()=>JSON.stringify([...document.querySelectorAll("i")].map(card=>{const r=card.getBoundingClientRect();let text="";'
      + 'for(let y=' + step / 2 + ';y<' + cell[1] + ';y+=' + step + ')for(let x=' + step / 2 + ';x<' + cell[0] + ';x+=' + step + '){const e=document.elementFromPoint(x,r.y+y);text+=e===card?"-":e.localName[0]}return text})))')));
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const { agent, results } = measureBoxPixels(visibilityCards, cell, font + styleSheet);
const hits = measureHits(visibilityCards);
const text = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"step":' + step + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + visibilityCards.map((html, i) => '  ' + JSON.stringify({ html, hits: hits[i], pixels: results[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'visibility.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/visibility.json').toString());
console.log('Chrome 159 · 숨긴 요소', visibilityCards.length, '가지 · 점', hits.join('').length, '개');
