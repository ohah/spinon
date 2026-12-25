// 문서 안의 스크롤 상자를 움직일 수 있는 범위를 Chrome에서 재서 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { atScale } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { extentStyle, scale, scrollBoxes, viewport } from './scroll-box-samples.mjs';

const [capture, seed] = process.argv.slice(2);
const samples = scrollBoxes(seed ? { seed: Number(seed) } : {});
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

/** 상자마다 `[왼쪽 끝, 위쪽 끝, 오른쪽 끝, 아래쪽 끝]`을 기기의 픽셀로 잰다. 상자는 문서 순서로 놓는다. */
function measure(scale) {
  const session = 'spinon-scroll-boxes-' + process.pid + '-' + String(scale).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...atScale(scale), ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 8 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-scroll-boxes-'));
  try {
    // 모바일처럼 자리를 차지하지 않는 스크롤 막대를 쓴다.
    const page = join(temp, 'page.html');
    writeFileSync(page, '<!doctype html><meta charset="utf-8"><style>iframe{border:0;display:block;width:' + viewport[0] + 'px;height:' + viewport[1] + 'px}</style><script>'
      + 'const samples=' + JSON.stringify(samples) + ',style=' + JSON.stringify(font + extentStyle + '::-webkit-scrollbar{display:none}') + ';</script>');
    call('open', pathToFileURL(page).href);
    if (scale !== 1) call('set', 'viewport', '800', '600', String(scale));
    assert.equal(JSON.parse(call('eval', 'devicePixelRatio')), scale);
    const measured = JSON.parse(call('eval', '(async()=>{const out=[];for(const html of samples){const f=document.createElement("iframe");document.body.append(f);const d=f.contentDocument;d.open();'
      + 'd.write("<!doctype html><html><head><style>"+style+"</style></head><body>"+html+"</body></html>");d.close();await Promise.all([...d.fonts].map(x=>x.load()));await d.fonts.ready;'
      + 'out.push([...d.querySelectorAll("ul")].map(s=>{s.scrollTo(-1e6,-1e6);const a=[s.scrollLeft,s.scrollTop];s.scrollTo(1e6,1e6);const b=[s.scrollLeft,s.scrollTop];s.scrollTo(0,0);return [...a,...b].map(v=>v*devicePixelRatio)}));f.remove();}return out})()'));
    const agent = JSON.parse(call('eval', 'navigator.userAgent'));
    assert.match(agent, /Chrome\/159\./);
    return [agent, measured.map(boxes => boxes.map(ends => ends.map(end => {
      assert.ok(Math.abs(end - Math.round(end)) < 0.01, String(end));
      return Math.round(end) + 0;
    })))];
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const [agent, plain] = measure(1);
const [, phone] = measure(scale);
const text = '{"agent":' + JSON.stringify(agent) + ',"viewport":' + JSON.stringify(viewport) + ',"scale":' + scale + ',"style":' + JSON.stringify(extentStyle) + ',"cases":[\n'
  + samples.map((html, i) => '  ' + JSON.stringify({ html, ends: plain[i], phone: phone[i] })).join(',\n') + '\n]}\n';
if (capture) writeFileSync(join(capture, 'scroll-boxes.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/scroll-boxes.json').toString());
console.log('Chrome 159 · 스크롤 상자', plain.flat().length, '개 · 움직이는 상자', plain.flat().filter(ends => ends.some(Boolean)).length, '개');
