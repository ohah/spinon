// 기본 앱에서 쓰는 문서와 스크립트를 같은 순서로 열고 색과 입력 대상을 확인한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { read, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-clip-path';
const html = new URL('../../tests/fixtures/css/c23/' + name + '.html', import.meta.url);
const script = read('tests/fixtures/css/c23/' + name + '-update.js');
const dir = mkdtempSync(join(tmpdir(), 'spinon-clip-'));
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-filters-' + process.pid, '--allow-file-access', ...args], { encoding: 'utf8', timeout: 30000 }).trim();

const xs = [5, 15, 27, 41, 51, 63, 75, 89, 99], ys = [5, 10, 20, 32, 43, 54, 59];
const colors = { a: [46, 113, 151], d: [245, 158, 81], o: [215, 227, 238] };

function measure(xs, ys) {
  return [...document.querySelectorAll('article')].map(article => {
    const { x, y, width, height } = article.getBoundingClientRect();
    const owner = (x, y) => {
      const target = document.elementFromPoint(x, y);
      if (target === article) return 'a';
      if (target === article.firstElementChild) return 'd';
      if (target === article.parentElement) return 'o';
      throw new Error('다른 상자를 눌렀습니다');
    };
    const rows = ys.map(dy => xs.map(dx => {
      const name = owner(x + dx, y + dy);
      for (let j = -2; j <= 2; ++j) {
        for (let i = -2; i <= 2; ++i) {
          if (owner(x + dx + i, y + dy + j) !== name) return '-';
        }
      }
      return name;
    }).join(''));
    return { box: [x, y, width, height], rows };
  });
}

try {
  call('set', 'viewport', '360', '520');
  call('open', html.href);
  const agent = JSON.parse(call('eval', 'navigator.userAgent')).match(/Chrome\/\d+/)[0];
  assert.equal(agent, 'Chrome/159');
  const reference = { agent, xs, ys, colors, inputSha256: sha(readFileSync(html)), updateSha256: sha(script) };
  for (const state of ['initial', 'changed']) {
    if (state === 'changed') call('eval', script.toString());
    call('eval', 'new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))');
    const cases = JSON.parse(call('eval', '(' + measure.toString() + ')([' + xs + '],[' + ys + '])'));
    assert.equal(cases.length, 12);
    const image = join(dir, state + '.png');
    call('screenshot', image);
    const screen = decodeRgbaPng(readFileSync(image));
    assert.deepEqual([screen.width, screen.height], [360, 520]);
    reference[state] = cases.map(({ box, rows }, i) => {
      assert.deepEqual(box, [12 + 116 * (i % 3), 56 + 80 * Math.floor(i / 3), 104, 64]);
      assert.ok(rows.join('').replaceAll('-', '').length >= 24);
      for (const [j, row] of rows.entries()) {
        for (const [k, hit] of [...row].entries()) {
          if (hit === '-') continue;
          const color = screen.getPixel(box[0] + xs[k], box[1] + ys[j]).slice(0, 3);
          assert.deepEqual(color, colors[hit], [state, i, j, k].join('/'));
        }
      }
      return rows;
    });
  }
  // 절대 위치와 고정 위치 자손이 부모에 잘리더라도 원점이 바뀌지는 않는다.
  for (const position of ['absolute', 'fixed']) {
    const body = '<div style="margin-left:20px;width:60px;height:60px;clip-path:inset(0 0 0 10px)">' +
      '<div style="position:' + position + ';top:0;left:0;width:40px;height:40px;background:red"></div></div>';
    call('eval', 'document.head.replaceChildren(); document.body.style.margin="0"; document.body.innerHTML=' + JSON.stringify(body));
    const hits = call('eval', '[22,34,46].map(x => document.elementFromPoint(x,15) === document.querySelector("div div"))');
    assert.deepEqual(JSON.parse(hits), [false, true, false], position);
  }
  if (process.argv.includes('--print')) {
    console.log(JSON.stringify(reference, null, 2));
  } else {
    assert.deepEqual(reference, JSON.parse(read('tests/fixtures/css/references/' + name + '.json')));
    console.log(agent, '두 상태의 도형과 입력 대상 일치');
  }
} finally {
  try { call('close'); } finally { rmSync(dir, { recursive: true, force: true }); }
}
