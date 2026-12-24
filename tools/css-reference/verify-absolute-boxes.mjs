// 글 사이에 있던 상자와 화면을 기준으로 놓은 상자의 자리를 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { anchorCases, anchorsPerPage, anchorStyle, fixedCases, fixedStep, fixedStyle, pointCases, rootCases, screen, turnedCases } from './absolute-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

const base64 = path => read('tests/fixtures/resources/c15/' + path).toString('base64');
const fonts = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + base64('Ahem.ttf') + ')}';
const session = 'spinon-absolute-' + process.pid;
const temp = mkdtempSync(join(tmpdir(), 'spinon-absolute-'));
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
/** `script`는 상자를 배열로 돌려준다. 위치는 1/100픽셀까지 적는다. */
function measure(name, html, script) {
  const path = join(temp, name + '.html');
  writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>' + fonts + html);
  call('open', pathToFileURL(path).href);
  return JSON.parse(JSON.parse(call('eval', 'Promise.all([document.fonts.load("10px Ahem")]).then(()=>{const n=v=>Math.round(v*100)/100;const box=(e,o)=>{const r=e.getBoundingClientRect();return [n(r.x-o.x),n(r.y-o.y),n(r.width),n(r.height)]};return JSON.stringify(' + script + ')})')));
}
try {
  call('open', 'about:blank');
  call('set', 'viewport', String(screen[0]), String(screen[1]), '1');
  const anchors = [...anchorCases, ...turnedCases];
  const pages = Array.from({ length: Math.ceil(anchors.length / anchorsPerPage) }, (_, i) => anchors.slice(i * anchorsPerPage, (i + 1) * anchorsPerPage));
  const placed = pages.flatMap((page, i) => measure('anchors-' + i, anchorStyle + '</style>' + page.join(''), '[...document.querySelectorAll(".at")].map(e=>box(e,{x:0,y:0}))'));
  const fixed = fixedCases.map((html, i) => measure('fixed-' + i, fixedStyle + '</style><body>' + html, '(()=>{let hits="";const at=(x,y)=>document.elementFromPoint(x,y);for(let y=' + fixedStep / 2 + ';y<' + screen[1] + ';y+=' + fixedStep + ')for(let x=' + fixedStep / 2 + ';x<' + screen[0] + ';x+=' + fixedStep + '){const e=at(x,y);hits+=[[1,0],[-1,0],[0,1],[0,-1]].some(([a,b])=>at(x+a,y+b)!==e)?"?":e.localName[0]}return {box:box(document.querySelector("footer,nav"),{x:0,y:0}),hits}})()'));
  const roots = rootCases.map(([root, body], i) => measure('root-' + i, 'html{' + root + '}body{font:10px/10px Ahem;' + body + '}p{margin:0}</style><body><p>XXX XX</p>', '[...document.querySelectorAll("body,p")].map(e=>box(e,{x:0,y:0}))'));
  const points = pointCases.map(({ html, points }, i) => measure('point-' + i, fixedStyle + '</style><body>' + html, JSON.stringify(points) + '.map(([x,y])=>document.elementFromPoint(x,y).localName)'));
  const agent = JSON.parse(call('eval', 'navigator.userAgent'));
  const rows = (cases, boxes) => cases.map((html, i) => '  ' + JSON.stringify({ html, box: boxes[i] })).join(',\n');
  const text = '{"agent":' + JSON.stringify(agent) + ',"screen":' + JSON.stringify(screen) + ',"anchorsPerPage":' + anchorsPerPage + ',"anchorStyle":' + JSON.stringify(anchorStyle) + ',"fixedStyle":' + JSON.stringify(fixedStyle)
    + ',"anchors":[\n' + rows(anchors, placed) + '\n],"fixedStep":' + fixedStep + ',"fixed":[\n' + fixedCases.map((html, i) => '  ' + JSON.stringify({ html, ...fixed[i] })).join(',\n') + '\n],"points":[\n' + pointCases.map((item, i) => '  ' + JSON.stringify({ ...item, hits: points[i] })).join(',\n') + '\n],"roots":[\n' + rootCases.map((styles, i) => '  ' + JSON.stringify({ styles, boxes: roots[i] })).join(',\n') + '\n]}\n';
  const [capture] = process.argv.slice(2);
  if (capture) writeFileSync(join(capture, 'absolute-boxes.json'), text);
  else assert.ok(text === read('tests/fixtures/css/references/absolute-boxes.json').toString());
  console.log('Chrome 159 · 글 사이의 자리', anchors.length, '가지 · 화면 기준', fixed.length, '가지 · html과 body', roots.length, '가지');
} finally {
  try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
}
