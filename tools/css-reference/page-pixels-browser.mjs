// 화면마다 문서를 하나씩 열고 스크롤한 뒤 픽셀과 입력을 받는 요소를 Chrome에서 읽는다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { atScale } from './box-pixels-browser.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const columns = 6;
const shorten = values => values.reduce((list, value) => {
  if (list.length && list.at(-1) === value) list[list.length - 2] += 1;
  else list.push(1, value);
  return list;
}, []);

/**
 * 문서마다 스크롤한 자리와 화면의 픽셀을 읽는다. 문서는 `html`과 `body`의 스타일, `head`와 `body`의 내용, 스크롤할 자리를 담는다.
 * `boxes`가 있으면 문서의 `ul`을 차례로 그 자리로 스크롤한다. `step`을 주면 그 간격으로 입력을 받는 요소의 첫 글자도 읽는다.
 * `cursors`이면 그 자리에서 마우스 포인터의 모양을 정하는 값의 첫 글자도 읽는다.
 * `layers`이면 문서마다 층을 따로 둔다. Chrome은 한 층에 복잡한 경로가 많으면 곡선을 다르게 칠한다.
 * `blocks`이면 인라인 요소 대신 그 요소를 담은 상자를 읽는다. `sizes`이면 문서를 끝까지 스크롤했을 때 보이는 크기도 읽는다.
 */
export function measurePages(pages, options) {
  // 한 화면에서 너무 많은 점을 물으면 개발자 도구가 기다리지 못한다. 반투명한 색은 화면의 자리에 따라 한 단계 다를 수
  // 있으므로 나누는 크기를 바꾸면 기준도 다시 만들어야 한다.
  const size = 100;
  const count = Math.ceil(pages.length / size);
  return Array.from({ length: count }, (_, i) => measureScreen(pages.slice(i * size, (i + 1) * size), options, i)).flat();
}

function measureScreen(pages, { style, cell, at, step = 0, blocks = false, sizes = blocks, layers = false, cursors = false }, index) {
  const session = 'spinon-pages-' + process.pid + '-' + index + '-' + String(at).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, '--color-scheme', 'light', ...atScale(at), ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-pages-'));
  const [path, shot] = ['page.html', 'shot.png'].map(name => join(temp, name));
  const size = [columns * cell[0], Math.ceil(pages.length / columns) * cell[1]];
  try {
    // 문서마다 화면이 따로 있어야 하므로 iframe에 담는다. 스크롤 막대는 모바일처럼 자리를 차지하지 않게 숨긴다. Chrome은
    // 스크롤하기 전에 그린 그림을 다시 쓸 때가 있으므로 스크롤을 마친 뒤에 처음 보여 준다.
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>body{margin:0}iframe{position:absolute;visibility:hidden;border:0;' + (layers ? 'will-change:transform;' : '') + 'width:' + cell[0] + 'px;height:' + cell[1] + 'px}</style><body></body><script>'
      + 'const pages=' + JSON.stringify(pages) + ',style=' + JSON.stringify(style + '::-webkit-scrollbar{display:none}') + ';window.ready=Promise.all(pages.map(async({html,head="",root="",body="",scroll,boxes=[]},i)=>{const f=document.createElement("iframe");'
      + 'f.style.left=i%' + columns + '*' + cell[0] + '+"px";f.style.top=Math.floor(i/' + columns + ')*' + cell[1] + '+"px";document.body.append(f);const d=f.contentDocument;d.open();'
      + 'd.write("<!doctype html><html style=\\""+root+"\\"><head><style>"+style+"</style>"+head+"</head><body style=\\""+body+"\\">"+html+"</body></html>");d.close();await Promise.all([...d.fonts].map(x=>x.load()));await d.fonts.ready;f.contentWindow.scrollTo(...scroll);[...d.querySelectorAll("ul")].forEach((s,n)=>boxes[n]&&s.scrollTo(...boxes[n]))})).then(()=>document.querySelectorAll("iframe").forEach(f=>f.style.visibility="visible"));</script>');
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', ...size.map(String), String(at));
    const evaluate = expression => JSON.parse(call('eval', expression));
    evaluate('ready.then(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1)))))');
    assert.match(evaluate('navigator.userAgent'), /Chrome\/159\./);
    const states = JSON.parse(evaluate('JSON.stringify([...document.querySelectorAll("iframe")].map(f=>{const w=f.contentWindow,d=f.contentDocument;let hits="",cursors="";const name=e=>' + (blocks ? '{while(w.getComputedStyle(e).display==="inline"&&e.localName!=="img")e=e.parentElement;return ' : '(') + 'e===d.body?"B":e===d.documentElement?"H":e.localName[0]' + (blocks ? '};' : ');') + ''
      + 'const blank=(e,x,y)=>{const holds=r=>r.left<=x&&x<r.right&&r.top<=y&&y<r.bottom;if([...e.getClientRects()].some(holds))return false;return ![...e.childNodes].some(n=>{if(n.nodeType!==3)return false;const r=d.createRange();r.selectNodeContents(n);return[...r.getClientRects()].some(holds)})};'
      + 'if(' + step + ')for(let y=' + step / 2 + ';y<' + cell[1] + ';y+=' + step + ')for(let x=' + step / 2 + ';x<' + cell[0] + ';x+=' + step + '){const e=d.elementFromPoint(x,y);hits+=[[1,0],[-1,0],[0,1],[0,-1]].some(([a,b])=>d.elementFromPoint(x+a,y+b)!==e)||e!==d.documentElement&&blank(e,x,y)?"?":name(e);' + (cursors ? 'cursors+=w.getComputedStyle(e).cursor[0]' : '') + '}'
      + 'return{at:[w.scrollX,w.scrollY],' + (sizes ? 'size:[d.documentElement.scrollWidth,d.documentElement.scrollHeight],' : '') + '...d.querySelector("ul")&&{boxes:[...d.querySelectorAll("ul")].map(s=>[s.scrollLeft,s.scrollTop])},hits' + (cursors ? ',cursors' : '') + '}}))'));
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
