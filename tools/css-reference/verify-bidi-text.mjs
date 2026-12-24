// 방향이 다른 글과 강제 줄바꿈을 섞은 문단에서 글자가 놓인 순서를 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { bidiParagraphs, bidiStyleSheet } from './bidi-text-samples.mjs';
import { withBrowser } from './colors-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';

const face = (name, file) => '@font-face{font-family:"' + name + '";src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/' + file).toString('base64') + ')}';
const font = face('Ahem', 'Ahem.ttf') + face('Noto Sans Arabic', 'c15-3/NotoSansArabic-VF.ttf');

/** 줄마다 공백을 뺀 글자와 상자를 왼쪽부터 잇는다. 상자는 □로 쓴다. */
async function measure() {
  await document.fonts.load('10px Ahem');
  await document.fonts.load('10px "Noto Sans Arabic"', '\u0627');
  return [...document.querySelectorAll('section')].map(section => {
    const lines = [[]];
    const keeps = getComputedStyle(section).whiteSpace.startsWith('pre');
    const visit = node => {
      if (node.localName === 'br') lines.push([]);
      else if (node.localName === 'i') lines.at(-1).push(['□', node.getBoundingClientRect().x]);
      else if (node.nodeType === Node.TEXT_NODE) {
        [...node.data].forEach((character, index) => {
          if (character === '\n' && keeps) lines.push([]);
          if (!character.trim() || character === '\u200f') return;
          const range = document.createRange();
          range.setStart(node, index);
          range.setEnd(node, index + 1);
          lines.at(-1).push([character, range.getBoundingClientRect().x]);
        });
      } else node.childNodes.forEach(visit);
    };
    visit(section);
    return lines.map(line => line.sort((a, b) => a[1] - b[1]).map(([character]) => character).join(''));
  });
}

const paragraphs = bidiParagraphs();
const { agent, measured } = withBrowser('bidi-text', ({ call, open }) => {
  open('<meta charset="utf-8"><style>' + font + bidiStyleSheet + '</style>' + paragraphs.join(''));
  call('set', 'viewport', '1000', '640', '1');
  const agent = JSON.parse(call('eval', 'navigator.userAgent'));
  return { agent, measured: JSON.parse(JSON.parse(call('eval', '(' + measure + ')().then(JSON.stringify)'))) };
});
assert.match(agent, /Chrome\/159\./);
assert.equal(measured.length, paragraphs.length);
const text = '{"agent":' + JSON.stringify(agent) + ',"style":' + JSON.stringify(bidiStyleSheet) + ',"cases":[\n' + paragraphs.map((html, i) => '  ' + JSON.stringify({ html, lines: measured[i] })).join(',\n') + '\n]}\n';
const [capture] = process.argv.slice(2);
if (capture) writeFileSync(join(capture, 'bidi-text.json'), text);
else assert.ok(text === read('tests/fixtures/css/references/bidi-text.json').toString());
console.log('Chrome 159 · 방향이 섞인 문단', paragraphs.length, '개 · 줄', measured.reduce((sum, lines) => sum + lines.length, 0), '개');
