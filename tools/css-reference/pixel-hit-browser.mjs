// 모든 픽셀의 색과 모든 지점의 입력 대상을 Chrome 159에서 기록하거나 저장한 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const ahem = read('tests/fixtures/resources/c15/Ahem.ttf');


async function measure(hitsEnd) {
  await document.fonts.load('20px Ahem');
  await document.fonts.ready;
  if ([...document.fonts].some(font => font.status !== 'loaded')) throw new Error('고정 글꼴 로드 실패');
  await Promise.all([...document.images].map(image => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  const elements = [...document.body.querySelectorAll('*')];
  const top = id => document.getElementById(id).getBoundingClientRect().y;
  const rows = [];
  for (let y = 0; y < top(hitsEnd); ++y) {
    const row = [];
    for (let x = 0; x < innerWidth; ++x) row.push(elements.indexOf(document.elementFromPoint(x, y)));
    rows.push(row);
  }
  const { x, y, width, height } = document.body.getBoundingClientRect();
  return { height: top('app'), rows, body: [x, y, width, height] };
}

// 가로로 이어진 같은 값과 그대로 반복되는 줄을 묶는다. [줄 수, 값, 너비, 값, 너비, …]
function compress(rows) {
  const result = [];
  for (const row of rows) {
    const runs = [];
    for (const value of row) {
      if (runs.at(-2) === value) runs[runs.length - 1] += 1;
      else runs.push(value, 1);
    }
    const last = result.at(-1);
    if (last && JSON.stringify(last.slice(1)) === JSON.stringify(runs)) last[0] += 1;
    else result.push([1, ...runs]);
  }
  return result;
}

// 상태마다 문서에서 [찾을 글자, 바꿀 글자]를 모두 바꾼 뒤 측정한다. 입력 대상은 `hitsEnd` 요소의 위쪽까지 기록한다.
export function verifyPixels({ name, states, hitsEnd, update = false }) {
  const html = read('tests/fixtures/css/c14/' + name + '.html');
  const reference = 'tests/fixtures/css/references/' + name + '.json';
  const output = process.argv[2];
  const session = 'spinon-pixels-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 8 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-pixels-'));
  try {
    const colors = [];
    const result = { inputSha256: sha(html), fontSha256: sha(ahem), states, colors };
    if (update) result.updateSha256 = sha(read('tests/fixtures/css/c14/' + name + '-update.js'));
    const font = '<style>@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' +
      ahem.toString('base64') + ')}div,button{font-family:Ahem !important}</style></head>';
    call('open', 'about:blank');
    call('set', 'viewport', '360', '780', '1');
    for (const [state, changes] of Object.entries(states)) {
      const source = changes.reduce((text, [before, after]) => {
        assert.equal(text.split(before).length, 2, before);
        return text.replace(before, () => after);
      }, html.toString());
      const page = join(temp, state + '.html');
      writeFileSync(page, source.replace('</head>', font));
      call('open', pathToFileURL(page).href);
      result.agent = JSON.parse(call('eval', 'navigator.userAgent'));
      assert.match(result.agent, /Chrome\/159\./);
      const script = '(' + measure + ')(' + JSON.stringify(hitsEnd) + ')';
      const { height, rows, body: frame } = JSON.parse(call('eval', script));
      const png = join(output ?? temp, 'chrome-' + state + '.png');
      call('screenshot', png);
      const image = decodeRgbaPng(readFileSync(png));
      assert.deepEqual([image.width, image.height], [360, 780]);
      const pixels = Array.from({ length: height }, (_, y) => Array.from({ length: 360 }, (_, x) => {
        const color = '#' + [...image.getPixel(x, y)].slice(0, 3).map(v => v.toString(16).padStart(2, '0')).join('');
        if (!colors.includes(color)) colors.push(color);
        return colors.indexOf(color);
      }));
      result[state] = { body: frame, pixels: compress(pixels), hits: compress(rows) };
    }
    if (output) {
      const text = JSON.stringify(result, null, 1).replace(/\[[-\d,\s]+\]/g, list => list.replace(/\s+/g, ''));
      writeFileSync(join(output, name + '.json'), text + '\n');
    } else {
      assert.deepEqual(result, JSON.parse(read(reference)));
    }
    console.log('Chrome 159 · 화면', Object.keys(states).length, '개 · 색', colors.length, '종류');
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}
