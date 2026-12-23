// 임시 문서에만 고정 글꼴을 넣고 실제 기본 앱에서 사용할 문서와 같은 요소를 측정한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read, sha } from './flex-grid-width-checks.mjs';

async function measure(cases, mixed) {
  if (cases) {
    document.body.replaceChildren();
    for (const { tag, layout, width, parent, markup, style, container: parentStyle } of cases) {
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
      if (parentStyle) container.style.cssText += ';' + parentStyle;
      label.className = 'label';
      label.style.cssText = 'width:' + width + ';' + (style ?? '');
      if (mixed) label.innerHTML = markup;
      else label.textContent = 'HHH HH HH';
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
    if (!mixed) {
      const range = document.createRange();
      range.selectNodeContents(element);
      const lines = [...range.getClientRects()].filter(r => r.width > 0)
        .map(r => [r.x - x, r.y - y, r.width]);
      return { box, lines };
    }
    // 요소 전체를 선택하면 인라인 상자와 그 안의 글자가 중복된다. 각 텍스트 노드만 잰다.
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const rows = [];
    const range = document.createRange();
    while (walker.nextNode()) {
      range.selectNodeContents(walker.currentNode);
      for (const rect of range.getClientRects()) {
        if (rect.width <= 0) continue;
        const center = rect.y + rect.height / 2 - y;
        const row = rows.at(-1);
        if (!row || Math.abs(row.center - center) >= 12) {
          rows.push({center, left: rect.x - x, right: rect.right - x});
        } else {
          row.left = Math.min(row.left, rect.x - x);
          row.right = Math.max(row.right, rect.right - x);
        }
      }
    }
    return { box, lines: rows.map(row => [row.left, row.right - row.left]) };
  });
}

// 고정 글꼴을 넣은 임시 문서를 Chrome 159로 열어 두 상태의 화면과 각 조건을 측정한다.
export function verifyReference(name, samples, measure, option, details = {}) {
  const file = 'tests/fixtures/css/' + (details.folder ?? 'c14') + '/' + name;
  const reference = 'tests/fixtures/css/references/' + name;
  const html = read(file + '.html');
  const update = read(file + '-update.js');
  const ahem = read('tests/fixtures/resources/c15/Ahem.ttf');
  const noto = read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf');
  const session = 'spinon-width-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });

  const temp = mkdtempSync(join(tmpdir(), 'spinon-width-'));
  const path = join(temp, 'scene.html');
  const capture = process.argv[2];
  const input = {
    inputSha256: sha(html), updateSha256: sha(update), fontSha256: sha(ahem), koreanSha256: sha(noto),
    ...details,
  };
  try {
    const style = '<style>@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' +
      ahem.toString('base64') + ')}@font-face{font-family:"Noto Sans KR";src:url(data:font/ttf;base64,' +
      noto.toString('base64') + ')}.label,.card{font-family:Ahem,"Noto Sans KR" !important}</style>';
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
    for (const state of ['initial', 'changed']) {
      if (state === 'changed') {
        call('eval', '(()=>{' + helper + update.toString() + '})()');
        call('snapshot', '-i');
      }
      input[state] = evaluate('(' + measure + ')(null,' + JSON.stringify(option) + ')');
      if (capture) call('screenshot', join(capture, 'chrome-' + state + '.png'));
    }
    const boxes = [];
    for (let i = 0; i < samples.length; i += 192) {
      boxes.push(...evaluate('(' + measure + ')(' + JSON.stringify(samples.slice(i, i + 192)) + ',' + JSON.stringify(option) + ')'));
    }
    assert.equal(boxes.length, samples.length);
    const results = samples.map((item, i) => ({ ...item, ...boxes[i] })).filter(item => !item.tiny);
    if (capture) {
      writeFileSync(join(capture, 'scene.json'), JSON.stringify(input, null, 2) + '\n');
      if (samples.length) writeFileSync(join(capture, 'cases.json'), '[\n' + results.map(v => '  ' + JSON.stringify(v)).join(',\n') + '\n]\n');
    } else {
      assert.deepEqual(input, JSON.parse(read(reference + '.json')));
      if (samples.length) assert.deepEqual(results, JSON.parse(read(reference + '-cases.json')));
    }
    console.log('Chrome 159 · 두 상태의 상자', input.initial.length, '개 · 크기와 줄 배치', results.length, '개');
  } finally {
    try { call('close'); } finally { rmSync(temp, {recursive:true,force:true}); }
  }
}

export function verifyWidths(name, variants, mixed = false, extra = []) {
  const samples = [];
  for (const tag of ['button', 'div']) {
    for (const layout of ['block', 'flex', 'column', 'stretch', 'column-reverse', 'row-reverse']) {
      for (const width of ['auto', 'min-content', 'max-content', 'fit-content']) {
        for (const parent of [52, 94, 136, 214]) {
          for (const variant of variants) {
            samples.push({ tag, layout, width, parent, ...variant });
          }
        }
      }
    }
  }

  samples.push(...extra);
  verifyReference(name, samples, measure, mixed);
}
