// iOS의 글꼴로 배치한 문서를 배율 3인 Chrome에서 찍고 글자의 자리를 잰다. macOS에 있는 같은 글꼴을 쓴다. 앱에서 스크롤한
// 기록이 있으면 같은 자리로 스크롤한 화면도 찍는다.
// 글자의 자리는 끝에 text를 붙였을 때만 저장한다.
// node tools/css-reference/shoot-ios-fonts.mjs <tests/fixtures/css의 폴더> <문서 이름> [text]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { read } from './flex-grid-width-checks.mjs';

const [folder, name, kept] = process.argv.slice(2);
const fixture = 'tests/fixtures/css/' + folder + '/' + name;
const proof = 'spec/internal/evidence/' + name + '/';

// 앱의 `sans-serif`는 Helvetica이고 한글은 Apple SD Gothic Neo이다. macOS의 Chrome은 이름이 Helvetica인 글꼴의 높이를 늘리므로
// 이름을 바꾼 글꼴을 넣는다. Apple 형식의 자간 표는 웹 글꼴에서 버려지므로 표준 형식으로 바꿔 담는다.
const collection = readFileSync('/System/Library/Fonts/Helvetica.ttc');

/** 부분표가 하나인 Apple 형식의 자간 표를 표준 형식으로 바꾼다. 글자 쌍의 목록은 같다. */
function standardKerning(table) {
  const [version, count, length] = [0, 4, 8].map(at => table.readUInt32BE(at));
  assert.deepEqual([version, count, table.readUInt16BE(12)], [0x10000, 1, 0]);
  const pairs = table.subarray(16, 8 + length);
  const header = Buffer.alloc(10);
  [0, 1, 0, 6 + pairs.length, 1].forEach((value, i) => header.writeUInt16BE(value, 2 * i));
  return Buffer.concat([header, pairs]);
}

/** 글꼴 모음에서 하나를 꺼내고 이름에 있는 Helvetica를 같은 길이의 다른 이름으로 바꾼다. */
function renamed(index) {
  const start = collection.readUInt32BE(12 + 4 * index);
  const count = collection.readUInt16BE(start + 4);
  const header = Buffer.from(collection.subarray(start, start + 12 + 16 * count));
  const tables = [];
  let end = header.length;
  for (let i = 0; i < count; ++i) {
    const record = 12 + 16 * i;
    const [offset, length] = [8, 12].map(at => header.readUInt32BE(record + at));
    let table = Buffer.from(collection.subarray(offset, offset + length));
    const tag = header.toString('latin1', record, record + 4);
    if (tag === 'kern') table = standardKerning(table);
    if (tag === 'name') {
      const wide = text => Buffer.from(text, 'utf16le').swap16().toString('latin1');
      const names = table.toString('latin1').replaceAll('Helvetica', 'Helvetixa').replaceAll(wide('Helvetica'), wide('Helvetixa'));
      table = Buffer.from(names, 'latin1');
    }
    header.writeUInt32BE(end, record + 8);
    header.writeUInt32BE(table.length, record + 12);
    tables.push(table, Buffer.alloc(-table.length & 3));
    end += table.length + (-table.length & 3);
  }
  return Buffer.concat([header, ...tables]).toString('base64');
}

const face = (family, source, weight, style) => '@font-face{font-family:' + family + ';src:' + source + ';font-weight:' + weight + ';font-style:' + style + '}';
const faces = [
  ...[[400, 'normal'], [700, 'normal'], [400, 'italic'], [700, 'italic']].map(([weight, style], index) => face('H', 'url(data:font/ttf;base64,' + renamed(index) + ')', weight, style)),
  ...[['Regular', 400], ['Medium', 500], ['SemiBold', 600], ['Bold', 700]].map(([suffix, weight]) => face('G', 'local("AppleSDGothicNeo-' + suffix + '")', weight, 'normal')),
].join('');
// macOS는 글자를 조금 굵게 칠한다.
const style = faces + 'body{font-family:H,G!important;-webkit-font-smoothing:antialiased}::-webkit-scrollbar{display:none}';
const withFonts = path => read(path).toString().replaceAll('sans-serif', 'H,G');

/** 글이 놓인 자리. 단위는 CSS px이고 획이 번지는 만큼 넓힌다. */
const areas = '(()=>{const out=[],walk=document.createTreeWalker(document.body,4);while(walk.nextNode()){const text=walk.currentNode;if(!text.data.trim())continue;'
  + 'const range=document.createRange();range.selectNodeContents(text);for(const r of range.getClientRects())if(r.width&&r.height)'
  + 'out.push([r.left-1.5,r.top-1,r.right+1.5,r.bottom+1].map(side=>Math.round(side*100)/100))}return JSON.stringify(out)})()';

/** 앱에서 끈 뒤의 기록. 이름은 `ios-` 뒤의 글이고, 자리는 문서와 스크롤 상자를 옮긴 기기의 픽셀 수다. */
const moves = state => readdirSync(new URL('../../' + proof + state, import.meta.url)).flatMap(file => {
  const at = file.match(/^ios-(\w+)\.json$/)?.[1];
  if (!at) return [];
  const { pageScrollPx: page, scrollBoxesPx: boxes = [] } = JSON.parse(read(proof + state + '/' + file));
  return [{ at, places: [page, ...boxes.map(([place]) => place)] }];
});
const height = JSON.parse(read(proof + 'initial/ios.json')).draw.match(/viewport_css_px=\d+x(\d+) /)[1];
// Chrome은 화면에 붙었다가 떨어진 상자의 그림을 다시 쓰므로 자리를 바꿀 때마다 새로 그리게 한다.
const scroll = places => '(()=>{const root=document.documentElement;root.style.display="none";root.offsetTop;root.style.display="";root.offsetTop;'
  + 'const boxes=[root,...[...document.body.querySelectorAll("*")].filter(e=>/auto|scroll/.test(getComputedStyle(e).overflow))];'
  + JSON.stringify(places) + '.forEach(([x,y],i)=>boxes[i].scrollTo(x/3,y/3));return JSON.stringify(boxes.map(e=>[e.scrollLeft*3,e.scrollTop*3]))})()';

const target = fileURLToPath(new URL('../../' + proof, import.meta.url));
const session = 'spinon-ios-fonts-' + process.pid;
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', session, '--color-scheme', 'light', '--args', '--force-device-scale-factor=3,--force-color-profile=srgb', ...args], { encoding: 'utf8', timeout: 60_000 });
const evaluate = expression => JSON.parse(call('eval', expression));
const temp = mkdtempSync(join(tmpdir(), 'spinon-ios-fonts-'));
try {
  const page = join(temp, 'page.html');
  writeFileSync(page, withFonts(fixture + '.html').replace('</head>', '<style>' + style + '</style></head>'));
  call('open', pathToFileURL(page).href);
  call('set', 'viewport', '360', height, '3');
  evaluate('new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1))))');
  assert.match(evaluate('navigator.userAgent'), /Chrome\/159\./);
  const loaded = evaluate('[...document.fonts].filter(font=>font.status==="loaded").map(font=>font.family+font.weight).join()');
  assert.match(loaded, /H400.*G400/);
  const helpers = read('examples/bootstrap/root-app.js').toString().split('const firstMeta')[0];
  const found = {};
  for (const state of ['initial', 'changed']) {
    if (state === 'changed') evaluate('(()=>{' + helpers + withFonts(fixture + '-update.js') + ';return new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1))))})()');
    found[state] = JSON.parse(evaluate(areas));
    call('screenshot', join(target, 'chrome-' + state + '.png'));
    for (const { at, places } of moves(state)) {
      assert.deepEqual(JSON.parse(evaluate(scroll(places))).slice(0, places.length), places, at);
      found[state + '-' + at] = JSON.parse(evaluate(areas));
      call('screenshot', join(target, 'chrome-' + state + '-' + at + '.png'));
      evaluate(scroll(places.map(() => [0, 0])));
    }
  }
  if (kept === 'text') writeFileSync(join(target, 'chrome-ios-text.json'), '{' + Object.entries(found).map(([state, rects]) => '"' + state + '":[\n' + rects.map(rect => '  ' + JSON.stringify(rect)).join(',\n') + '\n]').join(',') + '}\n');
  console.log('Chrome 159 ·', name, '·', loaded);
} finally {
  try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
}
