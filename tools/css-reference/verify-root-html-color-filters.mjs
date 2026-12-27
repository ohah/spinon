// 기본 앱에서 쓰는 문서와 스크립트를 같은 순서로 열고 색과 입력 대상을 확인한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { read, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const name = 'root-html-color-filters';
const html = new URL('../../tests/fixtures/css/c23/' + name + '.html', import.meta.url);
const script = read('tests/fixtures/css/c23/' + name + '-update.js');
const dir = mkdtempSync(join(tmpdir(), 'spinon-color-filters-'));
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-filters-' + process.pid, '--allow-file-access', ...args], { encoding: 'utf8', timeout: 30000 }).trim();

function measure() {
  const articles = [...document.querySelectorAll('article')];
  return articles.map((article, i) => {
    const { x, y, width, height } = article.getBoundingClientRect();
    const hits = [[12, 12], [52, 32], [88, 50]].map(([dx, dy]) => {
      const px = x + dx, py = y + dy;
      const element = document.elementFromPoint(px, py);
      if (element.closest('article') !== article) throw new Error('다른 상자를 눌렀습니다');
      return [px, py, element.localName];
    });
    return { i, box: [x, y, width, height], hits };
  });
}

try {
  call('set', 'viewport', '360', '520');
  call('open', html.href);
  const agent = JSON.parse(call('eval', 'navigator.userAgent')).match(/Chrome\/\d+/)[0];
  assert.equal(agent, 'Chrome/159');
  const reference = { agent, inputSha256: sha(readFileSync(html)), updateSha256: sha(script) };
  for (const state of ['initial', 'changed']) {
    if (state === 'changed') call('eval', script.toString());
    call('eval', 'new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))');
    const cases = JSON.parse(call('eval', '(' + measure.toString() + ')()'));
    assert.equal(cases.length, 15);
    const image = join(dir, state + '.png');
    call('screenshot', image);
    const screen = decodeRgbaPng(readFileSync(image));
    assert.deepEqual([screen.width, screen.height], [360, 520]);
    reference[state] = cases.map(({ i, box, hits }) => {
      assert.deepEqual(box, [12 + 116 * (i % 3), 56 + 80 * Math.floor(i / 3), 104, 64]);
      assert.deepEqual(hits.map(hit => hit[2]), ['article', 'div', 'article']);
      return hits.map(([x, y, tag]) => [x, y, tag, ...screen.getPixel(x, y).slice(0, 3)]);
    });
  }
  // 페이지로 번진 배경과 그 위에 있는 body 상자 안쪽을 따로 읽는다.
  for (const [target, rgb] of [['body', [255, 0, 0]], ['documentElement', [0, 255, 255]]]) {
    call('eval', 'document.head.replaceChildren(); document.body.replaceChildren(); ' +
      'document.body.style.cssText="height:20px;background:red"; ' +
      'document.' + target + '.style.filter="invert(1)"');
    call('eval', 'new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))');
    const image = join(dir, target + '.png');
    call('screenshot', image);
    const screen = decodeRgbaPng(readFileSync(image));
    for (const y of [15, 60]) assert.deepEqual(screen.getPixel(15, y).slice(0, 3), rgb);
  }
  if (process.argv.includes('--print')) {
    console.log(JSON.stringify(reference));
  } else {
    assert.deepEqual(reference, JSON.parse(read('tests/fixtures/css/references/' + name + '.json')));
    console.log(agent, '두 상태의 색과 입력 90점 일치');
  }
} finally {
  try { call('close'); } finally { rmSync(dir, { recursive: true, force: true }); }
}
