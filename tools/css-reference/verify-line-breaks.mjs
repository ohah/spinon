// 문자 두 개 사이에서 줄이 나뉘는지를 Chrome 159로 재서 저장된 자료와 비교한다. 폴더를 주면 그곳에 저장한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { read } from './flex-grid-width-checks.mjs';

const capture = process.argv[2];

const marks = Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i)).filter(char => !/[A-Za-z0-9]/.test(char));
const ascii = [...marks, 'A', 'H', 'a', 'z', '0', '1', '9'];
const others = ['\u00a0', '\u200b', '\u2060', '한', '글', 'ㄱ', '漢', '字', 'あ', 'ア', 'ッ', 'ー', '々', '、', '。',
  '「', '」', '（', '）', '《', '【', '】', '！', '？', '％', '；', '～', '〜', '・', '…', '—', '–', '“', '”', '‘', '’', '«', '»', '·',
  '°', '€', '₩', '£', '¥', '¢', '±', '℃', '‰', '×', '½', '§', '※', '→', '○', '★', '①', 'é', 'א', 'Ａ', '１', 'ｱ'];
const chars = [...ascii, ...others];
const contexts = ['HH', '한한', '11'];
const modes = {
  normal: '',
  'break-all': 'word-break:break-all',
  'keep-all': 'word-break:keep-all',
  strict: 'line-break:strict',
};

// 너비가 1px인 상자에 네 글자를 쓰고, 세 번째 글자가 새 줄에서 시작하는지 본다.
// 줄 끝의 공백은 자리가 없으므로 공백 앞의 글자와 견주고, 공백 앞에서 나뉘는지는 재지 않는다.
function measure(chars, contexts, modes) {
  document.head.innerHTML = '<style>div{width:1px;font:16px/24px sans-serif}</style>';
  const range = document.createRange();
  const top = (node, start, end) => {
    range.setStart(node, start);
    range.setEnd(node, end);
    return [...range.getClientRects()].at(-1).top;
  };
  const rows = [];
  for (const [mode, value] of Object.entries(modes)) {
    for (const context of contexts) {
      for (const before of chars) {
        const samples = chars.slice(1).map(after => {
          const sample = document.createElement('div');
          sample.style.cssText = value;
          sample.textContent = context[0] + before + after + context[1];
          return sample;
        });
        document.body.replaceChildren(...samples);
        const previous = before === ' ' ? 0 : 1;
        const breaks = samples.map(({ firstChild: text }) =>
          top(text, previous, previous + 1) < top(text, 2, 3) ? '1' : '0');
        rows.push([mode, context, before, breaks.join('')]);
      }
    }
  }
  return rows;
}

const browser = (args, input) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-line-breaks-' + process.pid, ...args],
  { encoding: 'utf8', input, timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
let rows;
try {
  browser(['open', 'about:blank']);
  assert.match(JSON.parse(browser(['eval', 'navigator.userAgent'])), /Chrome\/159\./);
  const call = `(${measure})(${[chars, contexts, modes].map(value => JSON.stringify(value)).join(',')})`;
  rows = JSON.parse(browser(['eval', '--stdin'], call));} finally {
  browser(['close']);
}

// 첫 줄에는 글자를, 그다음 줄마다 속성값, 앞뒤 문맥, 앞 글자, 공백을 뺀 뒤 글자마다 줄이 나뉘는지를 적는다.
const hex = bits => bits.match(/.{1,4}/g).map(part => parseInt(part.padEnd(4, '0'), 2).toString(16)).join('');
const lines = [chars.join('\t'), ...rows.map(([mode, context, before, bits]) => [mode, context, before, hex(bits)].join('\t'))];
const table = lines.join('\n') + '\n';
if (capture) writeFileSync(join(capture, 'line-breaks.txt'), table);
else assert.equal(table, read('tests/fixtures/css/references/line-breaks.txt').toString());
console.log(`Chrome 159 · 글자 쌍 ${rows.length * (chars.length - 1)}개`);
