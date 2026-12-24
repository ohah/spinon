// 화면보다 큰 문서를 스크롤할 수 있는 범위를 Chrome에서 재서 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read } from './flex-grid-width-checks.mjs';
import { pageSamples, pageStyle, viewport } from './page-scroll-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const samples = pageSamples(seed ? { seed: Number(seed) } : {});
const session = 'spinon-page-' + process.pid;
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 8 * 1024 * 1024 });
const temp = mkdtempSync(join(tmpdir(), 'spinon-page-'));
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
try {
  // 문서마다 화면이 따로 있어야 하므로 iframe에 담는다. 모바일처럼 자리를 차지하지 않는 스크롤 막대를 쓴다.
  const page = join(temp, 'page.html');
  writeFileSync(page, '<!doctype html><meta charset="utf-8"><style>iframe{border:0;display:block;width:' + viewport[0] + 'px;height:' + viewport[1] + 'px}</style><script>'
    + 'const samples=' + JSON.stringify(samples) + ',style=' + JSON.stringify(font + pageStyle + '::-webkit-scrollbar{display:none}') + ';</script>');
  call('open', pathToFileURL(page).href);
  const measured = JSON.parse(call('eval', '(async()=>{const out=[];for(const {html,body,content} of samples){const f=document.createElement("iframe");document.body.append(f);const d=f.contentDocument;d.open();'
    + 'd.write("<!doctype html><html style=\\""+html+"\\"><head><style>"+style+"</style></head><body style=\\""+body+"\\">"+content+"</body></html>");d.close();await Promise.all([...d.fonts].map(x=>x.load()));await d.fonts.ready;'
    + 'const w=f.contentWindow,s=d.scrollingElement;w.scrollTo(1e6,1e6);const m=[w.scrollX,w.scrollY];w.scrollTo(-1e6,-1e6);if(w.scrollX||w.scrollY)throw new Error("음수 범위");out.push([s.scrollWidth,s.scrollHeight,...m]);f.remove();}return out})()'));
  const agent = JSON.parse(call('eval', 'navigator.userAgent'));
  assert.match(agent, /Chrome\/159\./);
  const text = '{"agent":' + JSON.stringify(agent) + ',"viewport":' + JSON.stringify(viewport) + ',"style":' + JSON.stringify(pageStyle) + ',"cases":[\n' + samples.map((sample, i) => '  ' + JSON.stringify({ ...sample, extent: measured[i] })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, 'page-scroll-extents.json'), text);
  else assert.ok(text === read('tests/fixtures/css/references/page-scroll-extents.json').toString());
  console.log('Chrome 159 · 스크롤 범위', samples.length, '가지 · 넘친 문서', measured.filter(([, , x, y]) => x || y).length, '가지');
} finally {
  try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
}
