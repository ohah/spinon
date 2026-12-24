// 글이 없는 인라인 요소가 있는 문단의 줄과 요소의 자리를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { withBrowser } from './colors-browser.mjs';
import { emptyParagraphs, emptyStyleSheet } from './empty-inline-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

/** 문단마다 크기와, 인라인 요소가 줄마다 차지하는 테두리 상자, 글자가 이어지는 구간을 문단의 왼쪽 위에서 잰다. */
async function measure() {
  await document.fonts.load('10px Ahem');
  const round = value => Math.round(value * 1000) / 1000;
  return [...document.querySelectorAll('section')].map(section => {
    const origin = section.getBoundingClientRect();
    const rect = r => [round(r.x - origin.x), round(r.y - origin.y), round(r.width), round(r.height)];
    const texts = [];
    const walker = document.createTreeWalker(section, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const range = document.createRange();
      range.selectNodeContents(walker.currentNode);
      for (const r of range.getClientRects()) if (r.width > 0) texts.push(rect(r).slice(0, 3));
    }
    const inlines = [...section.querySelectorAll('em,span')].map(item => [...item.getClientRects()].map(rect));
    return { size: rect(origin).slice(2), inlines, texts };
  });
}

const paragraphs = emptyParagraphs();
const { agent, measured } = withBrowser('empty-inlines', ({ call, open }) => {
  open('<style>' + font + emptyStyleSheet + '</style>' + paragraphs.join(''));
  call('set', 'viewport', '360', '640', '1');
  const agent = JSON.parse(call('eval', 'navigator.userAgent'));
  return { agent, measured: JSON.parse(JSON.parse(call('eval', '(' + measure + ')().then(JSON.stringify)'))) };
});
assert.match(agent, /Chrome\/159\./);
assert.equal(measured.length, paragraphs.length);
const text = '{"agent":' + JSON.stringify(agent) + ',"style":' + JSON.stringify(emptyStyleSheet) + ',"cases":[\n' + paragraphs.map((html, i) => '  ' + JSON.stringify({ html, ...measured[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'empty-inlines.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/empty-inlines.json').toString());
console.log('Chrome 159 · 글이 없는 요소가 있는 문단', paragraphs.length, '개 · 요소', measured.reduce((sum, item) => sum + item.inlines.length, 0), '개');
