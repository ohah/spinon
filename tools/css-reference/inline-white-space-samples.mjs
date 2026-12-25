import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. */
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0}body,section,b,code,em,kbd{font:10px/16px Ahem}'
  + 'section{margin:8px 12px;color:#c9507a;background-color:#ffe9a8}b{color:#142a46;background-color:#90dbc7}code{color:#2f855a;background-color:#f4b183}em{background-color:#a9d18e}kbd{display:inline-block;background-color:#d5dde5}';
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/underline|line-through/.test(html)).slice(0, 80);

const card = (style, content) => '<ul><section style="' + style + '">' + content + '</section></ul>';
const box = '<kbd style="width:25px;height:9px"></kbd>';
const nowrap = (text, more = '') => '<b style="white-space:nowrap' + more + '">' + text + '</b>';
const pre = text => '<b style="white-space:pre">' + text + '</b>';
const own = (style, text) => '<b style="' + style + '">' + text + '</b>';
/** 규칙을 하나씩 담은 글 */
const contents = [
  // 줄을 나누지 않는 요소의 안과 양옆
  'XX ' + nowrap('XXX XXX') + ' XX', 'XXX' + nowrap(' XXXX') + ' XX', 'XXX' + nowrap('XXX ') + 'XXXXX', 'XXX ' + nowrap('XXX ') + ' XXXX', 'XXXX' + nowrap('XXXX') + 'XXXX', nowrap('XXX XX') + nowrap('XX XX'), nowrap('XXX XX') + ' ' + nowrap('XX XX'),
  nowrap('水火木金') + '水火木金', '水火木' + nowrap('金土水火木'), nowrap('水火木金') + nowrap('土水火木'), 'XXXX-' + nowrap('XXXX'), nowrap('XXXX-') + 'XXXX', 'XXXX' + nowrap(' ') + 'XXXX', nowrap('XXX XXX') + ', XX', 'XX ' + nowrap('XXXX XXXX XXXX') + ' X', nowrap('XX <code>XXXX</code> XXXX'), 'XX <code>XXXX</code>' + nowrap(' XXXX'),
  // 상자와 글이 없는 요소, 여백
  'XXX' + nowrap(box + 'XXX') + 'XX', nowrap('XXX XX') + box, nowrap('XXX XX ') + box, 'XX' + box + nowrap('XXX XX'), 'XXX ' + nowrap('XX XX', ';padding:0 6px') + ' XX', 'XXX ' + nowrap('XXXX', ';margin:0 -4px 0 9px') + 'XXXX', nowrap('水火木') + '<code></code>水火木金', nowrap('水火木<code></code>') + '水火木金', nowrap('XXX <code></code>') + 'XXX XX', nowrap('') + 'XXX XX XXX', 'XXX ' + nowrap(' ') + ' XXXX XX',
  // 공백과 줄바꿈을 지키는 요소
  'XX ' + pre('X   X\nXX') + ' XX', 'XX ' + pre(' X ') + ' XX XX', 'XX' + pre('  ') + '   XX', 'XX  ' + pre('  X') + ' XX', 'XXX' + pre('\n') + '  XX', 'XXX  ' + pre('\nXX'), 'XXX' + pre('XX ') + 'XXXX', pre('  X') + ' XXX XXX', 'X ' + pre('XX  '), 'XXXXXX' + pre('   XX') + ' XX', 'XX ' + pre('XX\n\nX') + 'X', 'X<br>' + pre('  XX') + ' XXX',
  ...['pre-wrap', 'pre-line', 'break-spaces'].flatMap(value => ['XX ' + own('white-space:' + value, 'X    XXXXX') + ' XX', 'XXXX' + own('white-space:' + value, '   ') + 'XXXX', 'XX ' + own('white-space:' + value, 'X  \n  XX') + ' XX', 'XXXXXX' + own('white-space:' + value, ' XX ') + ' X']),
  // 줄을 나누지 않는 문단에서 나누는 요소
  ...['nowrap', 'pre', 'pre-wrap'].flatMap(outer => ['XX <code style="white-space:normal">XXX  XXX</code> XXXX', 'XX  <code style="white-space:normal">XXXX</code>  XXXX XX', '水火<code style="white-space:normal">木金土水</code>火木金土', 'XX <code style="white-space:nowrap">XX   XX</code>  XX', 'X' + box + '<code style="white-space:normal">XXX</code>' + box].map(text => own('white-space:' + outer, text))),
  // 낱말 안에서 나누는 요소
  ...['word-break:break-all', 'overflow-wrap:anywhere', 'overflow-wrap:break-word'].flatMap(value => ['XX ' + own(value, 'XXXXXXXXXXXX') + ' XX', own(value, 'XXXX') + 'XXXXXXXX', 'XXXXXXXX' + own(value, 'XXXXX'), 'XX ' + own(value, 'XXXXX') + nowrap('XXXXX'), own(value, 'XXXX' + '<code style="white-space:nowrap">XXXXXXXXX</code>XXXX'), 'XX' + own(value, 'XX' + box + 'XXXXX') + 'XX']),
  '水火木金' + own('word-break:keep-all', '水火木金'), own('word-break:keep-all', '水火木金') + '水火木金', own('word-break:keep-all', '水火木金 水火木金'), own('word-break:keep-all', '水火木<code style="word-break:normal">金土水火</code>木金'),
];
const outers = ['width:80px', 'width:80px;text-align:right', 'width:80px;direction:rtl', 'width:max-content', 'width:min-content'];
const anchor = '<em style="position:absolute;width:9px;height:9px"></em>';
const ruleCards = [
  ...contents.flatMap(content => outers.map(outer => card(outer, content))),
  // 줄이 넘치거나 공백이 이어질 때만 보이는 규칙
  ...[
    ['width:min-content', box + nowrap(' X')], ['width:80px', 'XX' + box + nowrap(' XXXX') + ' X'], ['width:130px', 'XX, ' + nowrap('XX, XXX-XX' + box) + ', X'],
    ['width:110px;white-space:pre-wrap', ' <em>     ' + nowrap(' 水火木金', ';padding:0 4px') + '</em>'], ['width:120px;white-space:pre-wrap', ' ' + pre('   XXXXXXXXXX')], ['width:120px', own('white-space:pre-wrap', '   <em style="white-space:nowrap"> XXXXXXXXXX</em>')],
    ['width:120px', pre('XXX 水火木金 XX-XX') + ' ' + own('white-space:pre-wrap', ' ,')], ['width:61px', nowrap('X (XX)', ';margin:0 5px') + ' ' + own('white-space:pre-wrap;padding:0 4px', '  X ')], ['width:61px', nowrap('X (XX) X') + '  ' + own('white-space:pre-wrap', '  ') + 'X'],
    ['width:80px', 'X, ' + nowrap('XX-XX ') + '  X'], ['width:61px', nowrap(' X XX ') + '  <em style="padding:2px 7px">    X</em>'], ['width:61px', nowrap('  X XX XXX') + '  <em style="padding:2px 7px">  <code></code>  X</em>'], ['width:61px', nowrap('XXX XXX') + '<em style="margin:0 0 0 8px"> X</em>'],
    ['width:80px', 'X ' + nowrap(box + 'XXX ', ';margin:0 -4px') + ' X'], ['width:67px', 'X ' + nowrap(box + 'XXX', ';margin:0 -4px') + ' X'], ['width:60px', 'X ' + nowrap('XX<em style="padding:0 4px">X</em>X', ';margin:0 -4px') + ' X'], ['width:61px', nowrap(' X XX ') + '  <em style="padding:0 0 0 9px">    XXX XX</em>'], ['width:80px;white-space:nowrap', own('white-space:pre-line', 'XX') + '<em style="margin:0 5px"> X  XX-XX</em>XX'], ['width:97px', own('overflow-wrap:anywhere', 'XXX') + nowrap(' XXXXX', ';font-size:14px')], ['width:97px;overflow-wrap:break-word', 'XXX' + nowrap(' X, XX', ';padding:0 4px')],
    ['width:61px;text-align:right', 'X X ' + own('white-space:pre-wrap', ' XX')], ['width:61px', 'XXXXXX ' + own('white-space:pre-wrap', ' ')], ['width:61px', '<em>XX XXX</em> ' + own('white-space:pre-wrap', ' ') + ' '], ['width:80px', '<em>XXXXXXXXX</em> ' + own('white-space:pre-wrap', ' ')], ['width:80px', own('white-space:pre-wrap', nowrap('XX X水火木金 ') + ' ')], ['width:80px', 'XXXXXXXXXXXX ' + own('white-space:pre-wrap', '  X')],
    ['width:max-content;white-space:pre', ' ' + nowrap(' ') + '<br>'], ['width:136px', nowrap('X ') + ' <em style="white-space:pre"><br>  X</em>'], ['width:min-content;white-space:pre-wrap', '() ' + pre(' , ,')], ['width:97px', 'XXXXXXXXX <b style="font-size:14px"> <em>-</em>X</b>'],
    ['width:61px;direction:rtl;text-align:justify', 'X 水火 XX'], ['width:110px;direction:rtl;text-align:justify', '火木金 XXX XXXX'], ['width:110px;direction:rtl;text-align:justify', ' XX, 水火 水火 (XX)'], ['width:61px;direction:rtl', '-XX  ' + own('white-space:pre-wrap', '  ') + 'X'],
  ].map(([outer, content]) => card(outer, content)),
  // 줄임표와 줄 수 제한
  ...['XX ' + nowrap('XXX XXXX XXX'), nowrap('XXXX XXXX XXXX') + ' XX', 'XXX ' + nowrap('XXXX XXX XX ') + 'XX', 'XX ' + pre('XX  XXXX  X') + ' X', 'XXXXXX' + own('white-space:pre-wrap', '   XX'), 'XXXXXXXX' + own('word-break:break-all', 'XXXXXXX'), nowrap('XX XXXXXXX', ';padding:0 5px') + 'XX X']
    .flatMap(content => ['text-overflow:ellipsis', 'text-overflow:ellipsis;white-space:nowrap', 'display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:1', 'display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2'].map(style => card('width:80px;overflow:hidden;' + style, content))),
  // 글 안에 있던 절대 위치 상자
  ...['XX ' + anchor + 'XX', 'XXXXXX ' + anchor + 'XXX', 'XXXXXX' + anchor + '  XXX', 'XXXX XXXX' + anchor].flatMap(content => [['', 'nowrap'], ['', 'pre'], ['white-space:nowrap', 'normal'], ['white-space:pre', 'normal']].map(([outer, value]) => card('width:80px;position:relative;' + outer, 'X ' + own('white-space:' + value, content) + ' XX'))),
];

/**
 * 요소마다 `white-space`와 `word-break`, `overflow-wrap`이 다른 카드. 문단에 요소를 늘어놓는다. `nests`이면 요소를 세
 * 겹까지 겹치고 음수 여백도 쓴다.
 */
export function whiteSpaceCards({ count = 255, seed = 20291201, nests = false } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, text) => next() < chance ? text : '';
  const word = () => pick(['X', 'XX', 'XXX', 'XXXX', 'XXXXX', '水火', '水火木金', 'XX-XX', 'XX,', '(XX)']);
  const words = count => Array.from({ length: count }, word).join(' ');
  const wrapping = () => pick(['white-space:nowrap', 'white-space:nowrap', 'white-space:nowrap', 'white-space:pre', 'white-space:pre-wrap', 'white-space:pre-line', 'word-break:break-all', 'word-break:keep-all', 'overflow-wrap:anywhere', 'overflow-wrap:break-word']);
  const element = depth => {
    const style = [
      wrapping(), maybe(0.3, 'padding:' + pick(['0 4px', '2px 7px', '0 0 0 9px'])), maybe(0.15, 'margin:' + pick(nests ? ['0 5px', '0 0 0 8px', '0 -4px'] : ['0 5px', '0 0 0 8px'])),
      maybe(0.1, 'font-size:14px'), maybe(0.08, 'border:1px solid #244878'),
    ].filter(Boolean).join(';');
    const name = pick(['b', 'code', 'em']);
    const content = nests && depth < 3 && next() < 0.5 ? run(depth + 1) : style.startsWith('white-space:pre') ? word() + pick([' ', '  ', '\n']) + words(pick([1, 2])) : words(pick([1, 2, 2, 3]));
    return '<' + name + ' style="' + style + '">' + content + '</' + name + '>';
  };
  const part = depth => {
    const kind = next();
    if (kind < 0.45) return words(pick([1, 1, 2, 3]));
    if (kind < 0.5) return box;
    if (kind < 0.54) return '<br>';
    return kind < 0.6 ? '<em>' + word() + '</em>' : element(depth);
  };
  const run = depth => Array.from({ length: depth ? pick([1, 2, 3]) : pick([2, 3, 4, 5]) }, (_, i) => (i ? pick([' ', ' ', ' ', '', ', ']) : maybe(nests ? 0.4 : 0, '  ')) + part(depth)).join('') + maybe(nests ? 0.2 : 0, ' ');
  const cards = Array.from({ length: count }, () => {
    const style = [
      'width:' + pick([44, 61, 80, 97, 110, 133]) + 'px', maybe(0.12, 'direction:rtl'), maybe(0.25, 'text-align:' + pick(['center', 'right', 'justify'])), maybe(0.1, 'text-indent:14px'), maybe(0.15, 'display:' + pick(['flex', 'inline-block'])),
      maybe(0.08, 'width:' + pick(['min-content', 'max-content'])), maybe(nests ? 0.4 : 0.12, 'white-space:' + pick(['nowrap', 'pre-line', 'pre-wrap'])), maybe(0.06, 'overflow-wrap:anywhere'),
    ].filter(Boolean).join(';');
    return card(style, run(0));
  });
  return [...cards, ...ruleCards];
}
