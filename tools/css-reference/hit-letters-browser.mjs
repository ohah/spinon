// 점마다 입력을 받는 요소를 Chrome에서 읽는다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

/**
 * 칸마다 `step`픽셀 간격의 점에서 입력을 받는 요소의 첫 글자를 이어 붙인다. 칸 자신은 `-`이다.
 * `skipsEdges`이면 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 `?`로 적는다. `skipsBlanks`이면 요소가 자신의
 * 상자와 글자 밖에서 입력을 받는 점도 `?`로 적는다. 줄이 상자의 위아래로 넘치면 Chrome은 그런 점을 만든다.
 */
export function measureHits(cards, cell, step, style, skipsEdges = false, skipsBlanks = false) {
  // 점마다 다섯 번 묻는 화면은 나눠서 읽는다.
  const size = skipsEdges ? 60 : cards.length;
  const pages = Array.from({ length: Math.ceil(cards.length / size) }, (_, i) => measurePage(i, cards.slice(i * size, (i + 1) * size), cell, step, style, skipsEdges, skipsBlanks));
  const hits = pages.flat();
  assert.equal(hits.length, cards.length);
  return hits;
}

/** 점이 요소의 상자와, 요소에 직접 놓인 글자의 밖에 있는지 확인한다. */
function isBlank(element, x, y) {
  const holds = r => r.left <= x && x < r.right && r.top <= y && y < r.bottom;
  if ([...element.getClientRects()].some(holds)) return false;
  return ![...element.childNodes].some(node => {
    if (node.nodeType !== 3) return false;
    const range = document.createRange();
    range.selectNodeContents(node);
    return [...range.getClientRects()].some(holds);
  });
}

function measurePage(page, cards, cell, step, style, skipsEdges, skipsBlanks) {
  const session = 'spinon-hits-' + process.pid + '-' + page;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-visible-'));
  const path = join(temp, 'scene.html');
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>' + style + 'i{display:block;font-style:normal;overflow:hidden;width:' + cell[0] + 'px;height:' + cell[1] + 'px}</style>'
      + cards.map(html => '<i>' + html + '</i>').join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', '360', String(cards.length * cell[1]), '1');
    return JSON.parse(JSON.parse(call('eval', (skipsBlanks ? 'const blank=' + isBlank + ';' : '') + 'document.fonts.load("16px Ahem").then(()=>JSON.stringify([...document.querySelectorAll("i")].map(card=>{const r=card.getBoundingClientRect();let text="";'
      + 'for(let y=' + step / 2 + ';y<' + cell[1] + ';y+=' + step + ')for(let x=' + step / 2 + ';x<' + cell[0] + ';x+=' + step + '){const at=(dx,dy)=>document.elementFromPoint(x+dx,r.y+y+dy);const e=at(0,0);text+=' + (skipsEdges ? '[[1,0],[-1,0],[0,1],[0,-1]].some(d=>at(...d)!==e)?"?":' : '') + (skipsBlanks ? 'blank(e,x,r.y+y)?"?":' : '') + 'e===card?"-":e.localName[0]}return text})))')));
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}
