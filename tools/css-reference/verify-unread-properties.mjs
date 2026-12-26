// 스타일 엔진이 읽지 못하는 속성이 Chrome의 화면을 바꾸는지 확인해 기준과 비교한다. 폴더를 주면 그곳에 저장한다. 그 폴더의
// `unread-names.json`에는 엔진이 읽지 못하는 이름을 적어 둔다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read } from './flex-grid-width-checks.mjs';
import { measurePages } from './page-pixels-browser.mjs';
import { cell, content, contentStyle, extra, values } from './unread-property-samples.mjs';

const [capture] = process.argv.slice(2);
const file = 'tests/fixtures/css/references/unread-properties.json';

/** Chrome이 아는 속성의 이름과, `values` 가운데 처음 값과 다르게 계산되는 값 */
function knownProperties(names) {
  const session = 'spinon-properties-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-properties-'));
  try {
    writeFileSync(join(temp, 'page.html'), '<!doctype html><body></body>');
    call('open', pathToFileURL(join(temp, 'page.html')).href);
    assert.match(JSON.parse(call('eval', 'navigator.userAgent')), /Chrome\/159\./);
    return JSON.parse(JSON.parse(call('eval', '(()=>{const names=new Set(getComputedStyle(document.body));'
      + 'for(const key in document.body.style){const name=key.replace(/[A-Z]/g,c=>"-"+c.toLowerCase());names.add(/^webkit-/.test(name)?"-"+name:name)}'
      + 'const known=[...names].filter(name=>CSS.supports(name,"initial")).sort();const listed=' + JSON.stringify(names ?? null) + ';'
      + 'const read=(name,value)=>{const e=document.createElement("p");e.style.setProperty(name,value);document.body.append(e);const own=e.style.cssText;const v=getComputedStyle(e).getPropertyValue(name);e.remove();return own&&v};'
      + 'return JSON.stringify(known.map(name=>[name,listed&&!listed.includes(name)?[]:' + JSON.stringify(values) + '.filter(v=>CSS.supports(name,v)&&read(name,v)!==read(name,"initial"))]))})()')));
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const reference = capture ? null : JSON.parse(read(file));
const listed = reference?.unread.map(({ name }) => name) ?? JSON.parse(readFileSync(join(capture, 'unread-names.json')));
const known = knownProperties([...listed, ...Object.keys(extra)]);
const candidates = known.filter(([name]) => listed.includes(name) || name in extra).flatMap(([name, found]) => [...new Set([...found, ...extra[name] ?? []])].map(value => [name, value]))
  // Chrome 159는 이름을 지은 `timeline-trigger`가 있는 문서를 여는 도중에 멈춘다.
  .filter(([name, value]) => !name.startsWith('timeline-trigger') || !value.startsWith('--'));
// 겹친 다단은 배치하는 데 아주 오래 걸리므로 `html`과 `body`에는 넣지 않는다.
const pages = [['--none', '0'], ...candidates].map(([name, value]) => ({ html: '<style>body *{' + name + ':' + value + '}</style>' + content, scroll: [0, 0] }));
const states = measurePages(pages, { style: contentStyle, cell, at: 1 }).map(({ pixels }) => JSON.stringify(pixels));
const unread = [...new Set(candidates.map(([name]) => name))].map(name => {
  const own = candidates.flatMap(([other, value], i) => other === name ? [[value, states[i + 1] === states[0]]] : []);
  return { name, same: own.filter(([, same]) => same).map(([value]) => value), drawn: own.filter(([, same]) => !same).map(([value]) => value) };
});
// 확인할 값을 찾지 못한 이름도 남긴다.
unread.push(...listed.filter(name => !unread.some(item => item.name === name)).map(name => ({ name, same: [], drawn: [] })));
unread.sort((a, b) => a.name < b.name ? -1 : 1);
const text = '{"agent":"Chrome/159","known":' + JSON.stringify(known.map(([name]) => name)) + ',"unread":[\n' + unread.map(item => '  ' + JSON.stringify(item)).join(',\n') + '\n]}\n';
if (capture) writeFileSync(join(capture, 'unread-properties.json'), text);
else assert.equal(text, read(file).toString());
console.log('Chrome 159 · 아는 속성', known.length, '가지 · 확인한 선언', candidates.length, '가지 · 화면이 달라진 선언', unread.flatMap(({ drawn }) => drawn).length, '가지');
