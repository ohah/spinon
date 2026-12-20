// 임시 문서에만 고정 글꼴을 넣고 실제 기본 앱에서 사용할 문서와 같은 요소를 측정한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read, sha } from './flex-grid-width-checks.mjs';

const file = 'tests/fixtures/css/c14/text-intrinsic-width';
const reference = 'tests/fixtures/css/references/text-intrinsic-width';
const html = read(file + '.html');
const update = read(file + '-update.js');
const ahem = read('tests/fixtures/resources/c15/Ahem.ttf');
const noto = read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf');
const session = 'spinon-text-width-' + process.pid;
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });

const samples = [];
for (const tag of ['button', 'div']) {
  for (const layout of ['block', 'flex', 'column', 'stretch', 'column-reverse', 'row-reverse']) {
    for (const width of ['auto', 'min-content', 'max-content', 'fit-content']) {
      for (const parent of [52, 94, 136, 214]) {
        for (const style of ['', 'white-space:nowrap', 'box-sizing:content-box', 'padding:0;border:0',
          'max-width:112px', 'min-width:106px', 'font-size:12px', 'word-break:break-all']) {
          samples.push({ tag, layout, width, parent, style });
        }
      }
    }
  }
}

async function measure(cases) {
  if (cases) {
    document.body.replaceChildren();
    for (const { tag, layout, width, parent, style } of cases) {
      const container = document.createElement('div');
      const label = document.createElement(tag);
      container.className = layout === 'block' ? 'block' : 'row';
      container.style.width = parent + 'px';
      if (layout === 'stretch') {
        container.style.flexDirection = 'column';
        container.style.alignItems = 'stretch';
      } else if (layout !== 'block' && layout !== 'flex') {
        container.style.flexDirection = layout;
      }
      label.className = 'label';
      label.style.cssText = 'width:' + width + ';' + style;
      label.textContent = 'HHH HH HH';
      container.append(label);
      document.body.append(container);
    }
  }
  await Promise.all([document.fonts.load('16px Ahem'), document.fonts.load('16px "Noto Sans KR"', '저장')]);
  await document.fonts.ready;
  if ([...document.fonts].some(font => font.status !== 'loaded')) throw new Error('고정 글꼴 로드 실패');
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  return [...document.querySelectorAll(cases ? '.label' : 'body div,body button')].map(element => {
    const { x, y, width, height } = element.getBoundingClientRect();
    const box = cases ? [width, height] : [x, y, width, height];
    if (!element.matches('.label')) return { box };
    const range = document.createRange();
    range.selectNodeContents(element);
    const lines = [...range.getClientRects()].filter(r => r.width > 0)
      .map(r => [r.x - x, r.y - y, r.width]);
    return { box, lines };
  });
}

const temp = mkdtempSync(join(tmpdir(), 'spinon-text-width-'));
const path = join(temp, 'scene.html');
const capture = process.argv[2];
const input = {
  inputSha256: sha(html), updateSha256: sha(update), fontSha256: sha(ahem), koreanSha256: sha(noto),
};
try {
  const style = '<style>@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' +
    ahem.toString('base64') + ')}@font-face{font-family:"Noto Sans KR";src:url(data:font/ttf;base64,' +
    noto.toString('base64') + ')}.label{font-family:Ahem,"Noto Sans KR" !important}</style>';
  writeFileSync(path, html.toString().replace('</head>', style + '</head>'));
  call('open', pathToFileURL(path).href);
  call('set', 'viewport', '360', '780', '1');
  call('snapshot', '-i');
  const evaluate = expr => JSON.parse(call('eval', expr));
  input.agent = evaluate('navigator.userAgent');
  input.viewport = evaluate('[innerWidth,innerHeight,devicePixelRatio]');
  assert.deepEqual(input.viewport, [360,780,1]);
  assert.match(input.agent, /Chrome\/159\./);
  const helper = read('examples/bootstrap/root-app.js').toString().split('const firstMeta')[0];
  for (const name of ['initial', 'changed']) {
    if (name === 'changed') {
      call('eval', '(()=>{' + helper + update.toString() + '})()');
      call('snapshot', '-i');
    }
    input[name] = evaluate('(' + measure + ')()');
    if (capture) call('screenshot', join(capture, 'chrome-' + name + '.png'));
  }
  const boxes = [];
  for (let i = 0; i < samples.length; i += 384) {
    boxes.push(...evaluate('(' + measure + ')(' + JSON.stringify(samples.slice(i, i + 384)) + ')'));
  }
  assert.equal(boxes.length, samples.length);
  const results = samples.map((item, i) => ({ ...item, ...boxes[i] }));
  if (capture) {
    writeFileSync(join(capture, 'scene.json'), JSON.stringify(input, null, 2) + '\n');
    writeFileSync(join(capture, 'cases.json'), '[\n' + results.map(v => '  ' + JSON.stringify(v)).join(',\n') + '\n]\n');
  } else {
    assert.deepEqual(input, JSON.parse(read(reference + '.json')));
    assert.deepEqual(results, JSON.parse(read(reference + '-cases.json')));
  }
  console.log('Chrome 159 · 두 상태의 상자', input.initial.length, '개 · 크기와 줄 배치', results.length, '개');
} finally {
  try { call('close'); } finally { rmSync(temp, {recursive:true,force:true}); }
}
