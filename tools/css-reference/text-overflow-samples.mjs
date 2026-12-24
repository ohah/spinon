import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
/** 줄임표는 문단의 색으로, 글은 `b`의 색으로 그려서 구별한다. 이름의 첫 글자로 입력을 받는 요소를 구별한다. */
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0}body,section,em,b,kbd,button{font:10px/16px Ahem}'
  + 'section{margin:20px 12px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;color:#c9507a;background-color:#ffe9a8}b{color:#142a46}em{background-color:#f4b183}kbd{display:inline-block;color:#2f855a;background-color:#90dbc7}button{display:block;margin:20px 12px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;border:0;padding:0;color:#c9507a;background-color:#d5dde5}';
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/underline|line-through/.test(html)).slice(0, 80);

/** 줄이면서 숨긴 상자가 층이거나 내용을 자르고, 안에 글이 있는 카드인지 여부 */
export const hidesText = html => /<kbd style="width:40px;(position|opacity|overflow)/.test(html);

const card = (style, content, tag = 'section') => '<ul><' + tag + ' style="' + style + '">' + content + '</' + tag + '></ul>';
const box = (width, style = '') => '<kbd style="width:' + width + 'px;height:9px;' + style + '"></kbd>';
const words = count => '<b>' + 'X'.repeat(count) + '</b>';
/** 규칙을 하나씩 담은 카드 */
const rareCards = [
  // 꼭 맞거나 한 글자만 넘친 줄, 줄임표도 들어가지 않는 줄
  ...[[100, 10], [100, 11], [105, 11], [109, 11], [15, 3], [10, 3], [8, 3], [0, 3]].map(([width, count]) => card('width:' + width + 'px', words(count))),
  // 들어가지 않는 상자는 통째로 숨기고, 첫 상자는 남긴다.
  ...[words(2) + box(90) + words(2), words(6) + box(20) + words(4), box(120) + words(2), box(95) + words(2), box(90) + words(2), words(3) + box(30, 'margin:0 10px') + words(9), words(9) + box(5) + box(5) + box(5)].map(content => card('width:100px', content)),
  // 숨긴 상자의 안쪽과, 자리를 옮겼거나 흐름을 벗어난 것
  card('width:100px', words(7) + '<kbd style="width:40px;position:relative;z-index:1">XXX</kbd>'),
  card('width:100px', words(7) + '<kbd style="width:40px"><p style="margin:0;position:relative;left:-12px;width:20px;height:9px;background-color:#244878"></p></kbd>'),
  card('width:100px', words(7) + '<kbd style="width:40px;opacity:.5">XXX</kbd>'), card('width:100px', words(7) + '<kbd style="width:40px;overflow:hidden">XXXXXX</kbd>'),
  card('width:100px;position:relative', words(12) + '<p style="position:absolute;top:0;right:0;margin:0;width:14px;height:7px;background-color:#244878"></p>'),
  // 줄임표가 요소의 여백 안에 놓이고, 뒤에 있는 요소의 배경은 남는다.
  ...['0 20px', '0 6px 0 30px'].flatMap(padding => ['XX', 'XXXXXXX'].map(word => card('width:100px', words(5) + '<b style="background-color:#90dbc7;padding:' + padding + '">' + word + '</b>' + words(4)))),
  card('width:100px', words(8) + '<em style="padding:0 12px"></em>'), card('width:100px', words(12) + '<em style="margin:0 0 0 -50px;padding:0 12px"></em>'),
  // 줄임표 대신 다른 글을 놓는다.
  ...['">"', '" XX"', '""', '"\\\\X"', '"XXXXXXXXXXXX"'].flatMap(ending => [words(12), words(4) + box(50) + words(4)].map(content => card('width:100px;text-overflow:' + ending.replaceAll('"', '&quot;'), content))),
  // 효과가 없는 상자
  card('width:100px;overflow:visible', words(12)), card('width:100px;text-overflow:clip', words(12)), card('width:100px;display:flex', words(12)), card('width:100px;display:flex', 'XXXXXXXXXXXX'), card('width:100px;display:grid', 'XXXXXXXXXXXX'),
  // 자식에게 이어지지 않는다.
  ...['', words(12)].map(first => card('width:100px', first + '<p style="margin:0;color:#142a46">XXXXXXXXXXXX</p>' + first)),
  // 여러 줄 가운데 넘친 줄만 줄인다.
  card('width:100px;white-space:normal', words(3) + ' ' + words(12) + ' ' + words(4)), card('width:100px', words(12) + '<br>' + words(4) + '<br>' + words(11)), card('width:100px;white-space:pre', '<b>XXX    XXXXXX</b>'),
  // 줄을 나누는 문단의 끝에 있는 글이 없는 요소가 넘친 것은 세지 않는다. 그 앞에서 끝나는 여백은 센다.
  ...['normal', 'nowrap', 'pre-line'].flatMap(space => [words(2) + '<em style="padding:0 20px"></em>', words(2) + ' ' + box(25) + '<em style="padding:0 9px"></em><em style="padding:0 9px"></em>', '<b style="padding:0 30px 0 0;background-color:#a9d18e">XX</b><em style="padding:0 5px"></em>', '<b style="padding:0 30px 0 0;background-color:#a9d18e">XX<em style="padding:0 5px"></em></b>', words(2) + '<em style="padding:0 20px"></em><br>' + words(1)].map(content => card('width:44px;white-space:' + space, content))),
  card('width:44px;white-space:normal;direction:rtl', words(2) + '<em style="padding:0 20px"></em>'),
  ...[words(8) + ' ' + '<em style="padding:0 9px"></em> ' + words(3), words(9) + '<em style="padding:0 9px"></em> ' + words(3), words(9) + '<em style="padding:0 9px"></em><br>' + words(3), box(90) + '<em style="padding:0 9px"></em><br>' + words(3), box(90) + '<em style="padding:0 9px"></em>' + words(3)].map(content => card('width:97px;white-space:normal', content)),
  // 줄바꿈을 품은 요소가 바로 뒤에서 끝나면 그 여백은 세지 않는다.
  ...['<b style="margin:0 5px">XXXX<br></b>', '<b><b style="margin:0 5px">XXXX</b><br></b>'].flatMap(content => ['', ';direction:rtl'].map(own => card('width:47px' + own, content))),
  // 줄 끝에서 시작해 바로 줄바꿈을 품은 요소는 여는 여백만 센다.
  ...['margin:0 0 0 8px', 'padding:0 0 0 8px', 'margin:0 8px 0 0;padding:0 8px 0 0', 'margin:0 -8px 0 8px;padding:0 9px 0 0'].flatMap(edge => ['', ';direction:rtl', ';white-space:normal'].map(own => card('width:90px' + own, words(9) + '<b style="' + edge + '"><br>X</b>'))),
  ...['<b style="margin:0 0 0 8px"><b><br>X</b></b>', '<b style="margin:0 0 0 8px"></b><br>X', '<b style="margin:0 0 0 -8px"><b style="padding:0 0 0 12px"><br>X</b></b>'].map(content => card('width:90px', words(9) + content)),
  // 줄바꿈을 품은 요소가 같은 줄에서 시작하고 끝난다. 글이 없는 요소가 줄바꿈의 앞에 있기도 하다.
  ...['<b style="padding:0 8px 0 0"><br></b>', '<b style="padding:0 0 0 8px"><br></b>', '<b style="padding:0 1px"><b style="padding:0 8px"><br></b></b>', '<b style="padding:0 1px 0 0"><b style="padding:0 8px 0 0"><br></b></b>', '<b style="padding:0 8px"><b style="margin:0 -8px"><br></b></b>', '<b style="padding:0 2px"><em style="padding:0 5px"></em><br>X</b>']
    .flatMap(content => ['', ';direction:rtl', ';white-space:normal', ';white-space:normal;direction:rtl'].map(own => card('width:90px' + own, words(9) + content))),
  // 오른쪽에서 왼쪽으로 쓰는 줄에서 줄바꿈이 든 요소의 배경은 자기 글자를 덮지 않는다.
  ...['', 'XXX' + box(14)].map(first => card('width:97px;direction:rtl', first + words(3) + '<b style="background-color:#90dbc7">XX<br></b>' + words(1))),
  card('width:97px;direction:rtl;white-space:normal', '<b style="background-color:#a9d18e">XXX</b>' + words(3) + '<b style="padding:0 7px"> XXX</b>'),
  // 줄의 첫 항목이 글이 없는 요소이면 그 뒤의 상자도 숨긴다. 상자의 왼쪽 여백은 두 번 센다.
  card('width:61px', '<em style="padding:3px 9px"></em> ' + box(48) + words(6)), card('width:80px', '<b style="padding:0 15px 0 0">XXXX</b>' + box(6, 'margin:0 0 0 7px') + words(4)),
  // 줄임표의 글꼴과 선은 문단의 것이다.
  card('width:100px;font-size:20px;line-height:24px', words(3) + '<b style="font-size:10px">XXXXXXXX</b>'), card('width:100px', words(2) + '<b style="font-size:20px">XXXXXX</b>'), card('width:100px', words(3) + '<b style="vertical-align:5px">XXXXXXXXX</b>'),
  ...[words(12), words(7) + box(20) + words(4)].flatMap(content => ['underline', 'line-through'].map(line => card('width:100px;text-decoration:' + line, content))), card('width:100px', '<b style="text-decoration:line-through">XXXXXXXXXXXX</b>'), card('width:100px;visibility:hidden', words(3) + '<b style="visibility:visible">XXXXXXXXXXXX</b>'),
  // 버튼의 글
  card('width:100px', words(12), 'button'), card('width:100px', words(3) + box(90), 'button'), card('width:100px;text-align:left', 'XXXXXXXXXXXX', 'button'),
];

/** 줄의 끝을 줄이는 카드. 방향과 정렬, 간격, 요소의 여백, 상자를 섞는다. */
export function shortenedCards({ count = 220, seed = 20290301 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const letters = () => pick(['X', 'XX', 'XXX', 'XXXX', 'XX X', 'XXXXXX', 'X XX XXX']);
  const style = values => ' style="' + values.filter(Boolean).join(';') + '"';
  const edges = () => [
    next() < 0.35 && 'padding:' + pick(['0 4px', '2px 7px', '0 0 0 12px', '0 15px 0 0']),
    next() < 0.2 && 'margin:' + pick(['0 5px', '0 0 0 8px', '0 -4px']),
    next() < 0.35 && 'background-color:' + pick(['#90dbc7', '#a9d18e']),
    next() < 0.12 && 'border-left:3px solid #244878',
  ];
  const item = depth => {
    const kind = next();
    if (kind < 0.62) return '<b' + style([...edges(), next() < 0.1 && 'text-decoration:underline', next() < 0.1 && 'vertical-align:' + pick(['4px', '-3px'])]) + '>' + letters() + '</b>';
    if (kind < 0.8) return '<kbd' + style(['width:' + pick([6, 14, 25, 48]) + 'px', 'height:' + pick([5, 9, 13]) + 'px', next() < 0.25 && 'margin:' + pick(['0 4px', '0 0 0 7px'])]) + '></kbd>';
    if (kind < 0.88) return '<em' + style(['padding:' + pick(['0 5px', '3px 9px'])]) + '></em>';
    if (kind < 0.92) return '<br>';
    return depth < 2 ? '<b' + style(edges()) + '>' + run(depth + 1, 3) + '</b>' : letters();
  };
  // 줄바꿈을 바로 품은 요소
  const broken = () => '<b' + style(edges()) + '><br>' + letters() + '</b>';
  const run = (depth, most) => Array.from({ length: 1 + Math.floor(next() * most) }, () => pick(['', '', ' ']) + item(depth)).join('');
  const section = () => card([
    'width:' + pick([44, 61, 80, 97, 110]) + 'px', next() < 0.2 && 'direction:rtl', next() < 0.2 && 'text-align:' + pick(['center', 'right', 'justify']),
    next() < 0.12 && 'letter-spacing:' + pick(['3px', '-1px']), next() < 0.12 && 'text-indent:' + pick(['14px', '-6px']), next() < 0.12 && 'padding:3px 9px',
    next() < 0.1 && 'white-space:' + pick(['normal', 'pre']), next() < 0.1 && 'text-decoration:underline', next() < 0.08 && 'line-height:9px',
  ].filter(Boolean).join(';'), run(0, 7));
  // 줄 끝에서 요소가 시작하고 바로 줄바꿈이 오는 줄
  const brokenSection = () => card('width:' + pick([44, 61, 80, 97, 110]) + 'px' + (next() < 0.3 ? ';direction:rtl' : '') + (next() < 0.2 ? ';white-space:normal' : ''), run(0, 4) + broken() + run(0, 2));
  return [...Array.from({ length: count }, section), ...Array.from({ length: Math.ceil(count / 8) }, brokenSection), ...rareCards];
}
