// 문서를 스크롤한 화면의 픽셀과 입력을 받는 요소를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { atScale } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cell, scale, scrolledPages, scrollStyle, step } from './page-scroll-samples.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const [capture, seed] = process.argv.slice(2);
const pages = scrolledPages(seed ? { seed: Number(seed) } : {});
const style = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}' + scrollStyle;
const columns = 6;
const shorten = values => values.reduce((list, value) => {
  if (list.length && list.at(-1) === value) list[list.length - 2] += 1;
  else list.push(1, value);
  return list;
}, []);

function measure(at) {
  const session = 'spinon-scrolled-' + process.pid + '-' + String(at).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...atScale(at), ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-scrolled-'));
  const [path, shot] = ['page.html', 'shot.png'].map(name => join(temp, name));
  const size = [columns * cell[0], Math.ceil(pages.length / columns) * cell[1]];
  try {
    // 문서마다 화면이 따로 있어야 하므로 iframe에 담는다. 스크롤 막대는 모바일처럼 자리를 차지하지 않게 숨긴다.
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>body{margin:0}iframe{position:absolute;border:0;width:' + cell[0] + 'px;height:' + cell[1] + 'px}</style><body></body><script>'
      + 'const pages=' + JSON.stringify(pages) + ',style=' + JSON.stringify(style + '::-webkit-scrollbar{display:none}') + ';window.ready=Promise.all(pages.map(async({html,scroll},i)=>{const f=document.createElement("iframe");'
      + 'f.style.left=i%' + columns + '*' + cell[0] + '+"px";f.style.top=Math.floor(i/' + columns + ')*' + cell[1] + '+"px";document.body.append(f);const d=f.contentDocument;d.open();'
      + 'd.write("<!doctype html><html><head><style>"+style+"</style></head><body>"+html+"</body></html>");d.close();await Promise.all([...d.fonts].map(x=>x.load()));await d.fonts.ready;f.contentWindow.scrollTo(...scroll)}));</script>');
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', ...size.map(String), String(at));
    const evaluate = expression => JSON.parse(call('eval', expression));
    evaluate('ready.then(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1)))))');
    assert.match(evaluate('navigator.userAgent'), /Chrome\/159\./);
    const states = JSON.parse(evaluate('JSON.stringify([...document.querySelectorAll("iframe")].map(f=>{const w=f.contentWindow,d=f.contentDocument;let hits="";const name=e=>e===d.body?"B":e===d.documentElement?"H":e.localName[0];'
      + 'const blank=(e,x,y)=>{const holds=r=>r.left<=x&&x<r.right&&r.top<=y&&y<r.bottom;if([...e.getClientRects()].some(holds))return false;return ![...e.childNodes].some(n=>{if(n.nodeType!==3)return false;const r=d.createRange();r.selectNodeContents(n);return[...r.getClientRects()].some(holds)})};'
      + 'for(let y=' + step / 2 + ';y<' + cell[1] + ';y+=' + step + ')for(let x=' + step / 2 + ';x<' + cell[0] + ';x+=' + step + '){const e=d.elementFromPoint(x,y);hits+=[[1,0],[-1,0],[0,1],[0,-1]].some(([a,b])=>d.elementFromPoint(x+a,y+b)!==e)||e!==d.documentElement&&blank(e,x,y)?"?":name(e)}'
      + 'return{at:[w.scrollX,w.scrollY],hits}}))'));
    call('screenshot', shot);
    const image = decodeRgbaPng(readFileSync(shot));
    assert.deepEqual([image.width, image.height], size.map(side => side * at));
    const [width, height] = cell.map(side => side * at);
    const color = (x, y) => [...image.getPixel(x, y)].slice(0, 3).map(value => value.toString(16).padStart(2, '0')).join('');
    return states.map((state, i) => {
      const [left, top] = [i % columns * width, Math.floor(i / columns) * height];
      const rows = shorten(Array.from({ length: height }, (_, y) => JSON.stringify(shorten(Array.from({ length: width }, (_, x) => color(left + x, top + y))))));
      return { ...state, pixels: Array.from({ length: rows.length / 2 }, (_, n) => [rows[2 * n], JSON.parse(rows[2 * n + 1])]) };
    });
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

for (const at of [1, scale]) {
  const name = 'scrolled-pages' + (at === 1 ? '' : '-' + at) + '.json';
  const states = measure(at);
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(cell) + ',"scale":' + at + ',"step":' + step + ',"style":' + JSON.stringify(scrollStyle) + ',"cases":[\n'
    + states.map(({ at: offset, hits, pixels }, i) => '  ' + JSON.stringify({ html: pages[i].html, scroll: offset, ...at === 1 && { hits }, pixels })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 · 배율', at, '·', states.length, '가지 · 스크롤한 문서', states.filter(({ at: [x, y] }) => x || y).length, '가지');
}
