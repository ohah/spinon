// 목록의 표시가 보여 주는 글과 픽셀을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cell, listCards, markerLists, styleSheet } from './list-samples.mjs';

/** 접근성 정보에서 목록마다 표시의 글을 문서 순서로 읽는다. */
function measureMarkers(lists) {
  const session = 'spinon-markers-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-markers-'));
  const path = join(temp, 'scene.html');
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8">' + lists.map(html => '<h1>목록</h1>' + html).join(''));
    call('open', pathToFileURL(path).href);
    const parts = call('snapshot').split(/heading "목록"/).slice(1);
    assert.equal(parts.length, lists.length);
    return parts.map(part => [...part.matchAll(/ListMarker ("(?:[^"\\]|\\.)*")/g)].map(match => JSON.parse(match[1])));
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const lists = markerLists();
const markers = measureMarkers(lists);
const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const { agent, results } = measureBoxPixels(listCards, cell, font + styleSheet);
const text = '{"agent":' + JSON.stringify(agent) + ',"cases":[\n' + lists.map((html, i) => '  ' + JSON.stringify({ html, markers: markers[i] })).join(',\n') + '\n]}\n';
const pixels = '{"agent":' + JSON.stringify(agent) + ',"cell":' + JSON.stringify(cell) + ',"style":' + JSON.stringify(styleSheet) + ',"cases":[\n'
  + listCards.map((html, i) => '  ' + JSON.stringify({ html, pixels: results[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
for (const [name, content] of [['list-markers.json', text], ['list-pixels.json', pixels]]) {
  if (capture) writeFileSync(join(capture, name), content);
  else assert.ok(content === read('tests/fixtures/css/references/' + name).toString(), name);
}
console.log('Chrome 159 · 목록', lists.length, '개 · 표시', markers.flat().length, '개 · 그림', listCards.length, '개');
