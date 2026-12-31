// 대소문자를 바꾼 글을 Chrome의 `innerText`에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { cssSession } from './agent-session.mjs';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read } from './flex-grid-width-checks.mjs';
import { transformParagraphs } from './text-transform-samples.mjs';

/** 문단마다 화면의 글과, 텍스트 노드마다 원래의 글과 바깥부터 놓은 요소의 `text-transform`을 읽는다. */
function readParagraphs() {
  return [...document.querySelectorAll('p')].map(p => {
    const sources = [];
    const walk = (node, owners) => {
      if (node.nodeType === 3) sources.push([node.data, owners]);
      else if (node.localName === 'br') sources.push(['\n', owners, true]);
      else for (const child of node.childNodes) walk(child, node === p ? owners : [...owners, getComputedStyle(node).textTransform]);
    };
    walk(p, []);
    return { text: p.innerText, transform: getComputedStyle(p).textTransform, sources };
  });
}

const paragraphs = transformParagraphs();
await cssSession('transform', temp => {
  const path = join(temp, 'scene.html');
  writeFileSync(path, '<!doctype html><meta charset="utf-8">' + paragraphs.join(''));
  return ['open', pathToFileURL(path).href];
}, async call => {
  const agent = JSON.parse(await call('eval', 'navigator.userAgent'));
  assert.match(agent, /Chrome\/159\./);
  const measured = JSON.parse(JSON.parse(await call('eval', 'JSON.stringify((' + readParagraphs + ')())')));
  assert.equal(measured.length, paragraphs.length);
  const text = '{"agent":' + JSON.stringify(agent) + ',"cases":[\n' + paragraphs.map((html, i) => '  ' + JSON.stringify({ html, ...measured[i] })).join(',\n') + '\n]}\n';
  const [capture] = process.argv.slice(2);
  if (capture) writeFileSync(join(capture, 'text-transform.json'), text);
  else assert.ok(text === read('tests/fixtures/css/references/text-transform.json').toString());
  console.log('Chrome 159 · 대소문자를 바꾼 문단', paragraphs.length, '개');
}, { maxBuffer: 16 * 1024 * 1024 });
