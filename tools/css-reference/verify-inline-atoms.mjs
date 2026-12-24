// 글 사이에 놓은 이미지와 `inline-block` 상자, `vertical-align`으로 옮긴 요소의 자리를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { withBrowser } from './colors-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { alignStyleSheet, aligned, atomParagraphs, image, styleSheet } from './inline-atom-samples.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';

/** 문단마다 크기와, 상자의 테두리 상자, 글자가 이어지는 구간의 왼쪽과 위, 너비를 문단의 왼쪽 위에서 잰다. */
async function measure() {
  await document.fonts.load('10px Ahem');
  await Promise.all([...document.images].map(image => image.decode()));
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
    return { size: rect(origin).slice(2), boxes: [...section.querySelectorAll('i,b,u,img,button')].map(box => rect(box.getBoundingClientRect())), texts };
  });
}

const [capture] = process.argv.slice(2);
for (const [name, paragraphs, style] of [['inline-atoms.json', atomParagraphs(), styleSheet], ['vertical-align.json', aligned.paragraphs(), alignStyleSheet]]) {
  const { agent, measured } = withBrowser(name.replace('.json', ''), ({ call, open }) => {
    open('<style>' + font + style + '</style>' + paragraphs.join(''));
    call('set', 'viewport', '360', '640', '1');
    const agent = JSON.parse(call('eval', 'navigator.userAgent'));
    return { agent, measured: JSON.parse(JSON.parse(call('eval', '(' + measure + ')().then(JSON.stringify)'))) };
  });
  assert.match(agent, /Chrome\/159\./);
  assert.equal(measured.length, paragraphs.length);
  const text = '{"agent":' + JSON.stringify(agent) + ',"image":' + JSON.stringify(image) + ',"style":' + JSON.stringify(style) + ',"cases":[\n' + paragraphs.map((html, i) => '  ' + JSON.stringify({ html, ...measured[i] })).join(',\n') + '\n]}\n';
  if (capture) writeFileSync(join(capture, name), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + name).toString(), name);
  console.log('Chrome 159 ·', name, '· 문단', paragraphs.length, '개 · 상자', measured.reduce((sum, item) => sum + item.boxes.length, 0), '개');
}
