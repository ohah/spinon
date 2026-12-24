import { generator } from './flex-tree-samples.mjs';

/** `i`는 글 사이의 상자이다. 줄은 강제로 바꾼 곳에서만 나뉜다. */
export const bidiStyleSheet = 'body{margin:0;width:900px}body,section,span,i{font:10px/20px Ahem,"Noto Sans Arabic"}section{margin:0}i{display:inline-block;width:7px;height:5px}';

/** 순서를 알아볼 수 있도록 종류마다 다른 글자를 쓴다. 아랍 문자는 뒤와 이어지지 않는 것만 쓴다. `sign`은 방향만 있고 보이지 않는다. */
const scripts = { latin: 'ABCDEFGH', arabic: 'ادذرزو', numbers: '٠١٢٣٤٥٦', digits: '123456789', marks: '.!?,:;-+/%$"()[]', sign: '\u200f' };

/** 규칙을 하나씩 담은 문단. 앞은 문단의 속성이다. */
const rareParagraphs = ['', ' dir="rtl"'].flatMap(own => [
  // 강제 줄바꿈의 앞뒤에 있는 문장 부호와 상자는 문단의 방향을 따른다.
  ...['AB.', 'AB!', 'اد.', 'AB (12)', '(اد)', 'اد 12', '12.', 'AB<i></i>', 'اد<i></i>', '<i></i>', 'AB "اد"'].flatMap(first => ['CD', 'رز', '.CD', '<i></i>رز', '34'].map(second => [own, first + '<br>' + second])),
  // 줄이 바뀌면 앞줄의 글이 뒷줄의 순서에 영향을 주지 않는다.
  ['', 'ا<br>12'], ['', 'ا<br>1-2'], [' dir="rtl"', 'ا<br>12%'], [own, 'AB (<br>CD)'], [own, 'اد [<br>CD]'], [own, 'AB<br>.<br>اد'], [own, 'AB.<br><br>!CD'],
  // 요소의 안과 공백을 남기는 문단에서도 같다.
  [own, 'AB <span>CD.<br>!EF</span> GH'], [own, '<span>AB!</span><br><span>(اد)</span>'], [own + ' style="white-space:pre-line"', 'AB.\nCD!\nاد?'], [own + ' style="white-space:pre-wrap"', 'AB. \n CD!\nاد? 12'],
]).map(([own, content]) => '<section' + own + '>' + content + '</section>');

/** 방향이 다른 글과 숫자, 문장 부호, 상자를 강제 줄바꿈과 섞은 문단 */
export function bidiParagraphs({ count = 700, seed = 20290201 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const word = () => {
    const letters = scripts[pick(['latin', 'latin', 'latin', 'arabic', 'arabic', 'arabic', 'numbers', 'digits', 'digits', 'marks', 'marks', 'marks', 'marks', 'sign'])];
    const start = Math.floor(next() * letters.length);
    return Array.from({ length: 1 + Math.floor(next() * 3) }, (_, i) => letters[(start + i) % letters.length]).join('');
  };
  const inline = depth => {
    const kind = next();
    if (kind < 0.72) return word();
    if (kind < 0.86) return '<br>';
    if (kind < 0.92 || depth === 2) return '<i></i>';
    return '<span>' + run(depth + 1, 4) + '</span>';
  };
  const run = (depth, most) => Array.from({ length: 1 + Math.floor(next() * most) }, () => pick(['', '', ' ']) + inline(depth)).join('');
  const paragraph = () => '<section' + (next() < 0.65 ? ' dir="rtl"' : '') + (next() < 0.1 ? ' style="white-space:' + pick(['nowrap', 'pre-line']) + '"' : '') + '>' + run(0, 9) + '</section>';
  return [...Array.from({ length: count }, paragraph), ...rareParagraphs];
}
