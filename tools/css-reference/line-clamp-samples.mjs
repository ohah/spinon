import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
/** 줄임표는 문단의 색으로, 글은 `b`의 색으로 그려서 구별한다. 이름의 첫 글자로 입력을 받는 요소를 구별한다. */
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0}body,section,em,b,kbd,p,article{font:10px/16px Ahem}'
  + 'section{display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2;overflow:hidden;margin:8px 12px;color:#c9507a;background-color:#ffe9a8}b{color:#142a46}em{background-color:#f4b183}kbd{display:inline-block;color:#2f855a;background-color:#90dbc7}p{margin:0;background-color:#d5dde5}';
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => {
  const kept = cards.filter(html => !/underline|line-through/.test(html));
  return [...kept.slice(0, 60), ...kept.slice(-20)];
};
/** 비교하는 카드 전체 */
export const allCards = () => [...clampedCards(), ...flowRootCards()];

const card = (style, content) => '<ul><section style="' + style + '">' + content + '</section></ul>';
const box = (width, height = 9, style = '') => '<kbd style="width:' + width + 'px;height:' + height + 'px;' + style + '"></kbd>';
const words = text => '<b>' + text + '</b>';
const long = words('XXXX XXXX XXX XXXX XX XXXXX XXXX');
/** 규칙을 하나씩 담은 카드 */
const rareCards = [
  // 줄 수보다 많거나 같거나 적은 글
  ...[1, 2, 3, 4, 9].map(lines => card('width:100px;-webkit-line-clamp:' + lines, long)),
  ...['XXXX XXXX', 'XXXX XXXX XXXX XXXX', 'XXXX XXXX XXXX XXXX X', 'XXXX XXXXX XXXX XXXXX X', 'XXXXXXXXXX XXXXXXXXXX X', 'XXXXXXXXXXXXX XXXXXXXXXXXXX XX'].map(text => card('width:100px', words(text))),
  // 넘친 줄은 자르지 않으면 그대로 보이고, 높이와 안쪽 여백은 보통 블록과 같이 정한다.
  ...['overflow:visible', 'overflow:visible;padding:5px', 'padding:5px 0 20px', 'height:60px', 'height:60px;overflow:visible', 'height:20px', 'min-height:44px', 'max-height:20px', 'box-sizing:border-box;padding:3px;height:50px', 'border:2px solid #345678', 'min-height:44px;overflow:visible', 'aspect-ratio:2'].map(style => card('width:100px;' + style, long)),
  // 줄 수를 읽는 방법
  ...['calc(1 + 1)', 'calc(1.6)', 'calc(1.4)', 'calc(0)', '+3'].map(lines => card('width:100px;-webkit-line-clamp:' + lines, long)),
  ...['0', '-1', '1.5', 'auto', '2px', '1 2'].map(lines => card('width:100px;-webkit-line-clamp:' + lines, long)), card('width:100px;--n:3;-webkit-line-clamp:var(--n)', long), card('width:100px;-webkit-line-clamp:3!important;-webkit-line-clamp:1', long),
  // 효과가 없는 상자와, 줄 수를 정하지 않은 상자
  ...['display:block', 'display:flow-root', 'display:flex', 'display:grid'].map(style => card('width:100px;overflow:visible;' + style, 'XXXX XXXX XXX XXXX XX XXXXX XXXX')),
  ...['none', 'initial', 'unset', 'var(--none)'].map(lines => card('width:100px;-webkit-line-clamp:' + lines, long)), card('width:60px;-webkit-line-clamp:none;white-space:nowrap;text-overflow:ellipsis', long), card('width:100px;-webkit-line-clamp:none;text-align:center;-webkit-box-pack:start', 'XX<br>XXXX'),
  // 줄 수를 정하지 않은 상자에 직접 놓인 공백만 있는 글은 버린다.
  ...['<b>XX</b> <b>XX</b>', 'X <b>XX</b> <b>XX</b> X', '<b>XX</b>\n<kbd style="width:9px;height:9px"></kbd> <b>XX</b>', '<b>XX </b> <b>XX</b>', '<b>X <b>X</b> <b>X</b></b>', '<b>XX</b> <br> <b>XX</b>'].flatMap(content => ['none', 'none;white-space:pre', '2'].map(lines => card('width:100px;-webkit-line-clamp:' + lines, content))),
  // 정렬과 방향은 줄임표를 놓기 전의 자리를 쓴다.
  ...['text-align:center', 'text-align:right', 'text-align:justify', 'direction:rtl', 'direction:rtl;text-align:center', 'text-indent:20px', 'text-indent:-20px', 'letter-spacing:2px', 'word-spacing:4px', 'line-height:9px', 'line-height:23px'].map(style => card('width:100px;' + style, long)),
  // 줄바꿈으로 끝난 줄과 빈 줄
  ...['XX<br>XX<br>XX', 'XX<br><br>XX', '<br><br>XX', 'XX<br>XX<br>', 'XX<br>XX<br><br>', '<br>XXXXXXXXXX<br>X', 'XX<br> XX <br>XX'].flatMap(text => ['', 'text-align:center', 'direction:rtl'].map(style => card('width:100px;' + style, text))),
  // 줄을 나누지 않거나 공백을 그대로 두는 글
  ...['nowrap', 'nowrap;text-overflow:ellipsis', 'pre', 'pre-line', 'pre-wrap', "nowrap;text-overflow:'XX'"].flatMap(space => [words('XXXX XXXX XXXX XXXX') + '<br>' + words('XX XXXXXXXX XXX') + '<br>' + words('XX XXXXXXXX XXX'), words('XX  XX\nXXXX  \nXX')].map(content => card('width:100px;white-space:' + space, content))),
  ...['anywhere', 'break-word'].map(wrap => card('width:75px;overflow-wrap:' + wrap, words('XXXXXXXXXXXXXXXXXXXXXXXXX'))), card('width:75px;word-break:break-all', words('XXX XXXXXXXXXXXXXXXXXXXXXX')),
  // 줄임표의 앞에 놓인 요소와 상자. 들어가지 않는 상자는 숨기고 줄의 첫 상자는 남긴다.
  ...[words('XX XXXX') + ' <b style="background-color:#90dbc7;padding:0 4px">XXXX XXX XXX XXX</b> ' + words('XX'), words('XX') + ' ' + box(70) + ' ' + words('XX XX XX XX XX'), words('XX XXXXXX XXXXX') + ' ' + box(40) + ' ' + words('XX XX XX XX'), words('XX XXXXXX XXXXX') + ' ' + box(30) + ' ' + words('XX XX XX XX'), words('XXXXXXXXXX') + ' ' + box(110) + ' ' + words('XX'), words('XXXXXXXXXX') + ' ' + box(95) + ' ' + words('XX'), words('XXXXXXXXXX XXX') + '<em style="padding:0 9px"></em> ' + words('XXXXXXXX'), words('XXXXXXXXXX') + ' <em style="padding:0 9px"></em>' + box(75) + ' ' + words('XX')].map(content => card('width:100px', content)),
  // 상자 안의 줄은 세지 않는다. 숨긴 줄에 있는 상자는 잘린다.
  card('width:100px;-webkit-line-clamp:1', '<kbd style="width:30px">X X X X</kbd> ' + words('XX XXXX XXXX')), card('width:100px;-webkit-line-clamp:1', words('XX') + ' <kbd style="width:20px">X X X X</kbd>'), card('width:100px;overflow:visible', long + ' ' + box(20)),
  // 글꼴과 선
  card('width:100px;text-decoration:underline', long), card('width:100px', words('XX') + ' <b style="text-decoration:line-through;font-size:14px">XXXX XXXX XXXX</b>'), card('width:100px;font-size:20px;line-height:24px;-webkit-line-clamp:1', '<b style="font-size:10px">XXXXXXXX XXXX XXX</b>'), card('width:100px', words('XXXX XXXXX XXXXXXXX') + ' <b style="font-size:20px">XXX</b>'), card('width:100px', words('XXXX') + ' <b style="font-size:20px">XXX</b> ' + words('XXXXXXXX XXXXXXXXXX')), card('width:100px;visibility:hidden', '<b style="visibility:visible">XXXX XXXX XXXX XXXX XXXX</b>'),
  // 문서 흐름을 벗어난 상자
  card('width:100px;position:relative', long + '<p style="position:absolute;top:0;right:0;width:14px;height:7px"></p>'), card('width:100px;position:relative;overflow:visible', long + '<p style="position:absolute;width:14px;height:7px"></p>'), card('width:100px', words('XX') + '<p style="display:none">XX</p>' + words('XX XXXX XXXX XXXX XX')),
  // 위아래 여백은 이웃과 합치고, 비어 있어도 자신의 여백끼리는 합치지 않는다.
  ...['margin:6px 12px', 'margin:6px 12px;display:flow-root', 'margin:6px 12px;display:block'].map(style => '<ul><p style="margin:0 0 9px">XX</p><section style="width:100px;' + style + '"></section><p style="margin:9px 0">XX</p><section style="width:100px;' + style + '">' + (style.includes('block') ? 'XX' : long) + '</section></ul>'),
  '<ul><section style="display:flow-root;width:100px"><p style="margin:9px 0">XX</p></section><section style="display:block;width:100px"><p style="margin:9px 0">XX</p></section></ul>',
  ...['li', 'button', 'span', 'h4'].map(tag => '<ul><' + tag + ' style="display:flow-root;font:10px/16px Ahem;margin:5px 12px;padding:0;border:0;width:70px;background-color:#90dbc7"><p style="margin:4px 0">XX</p></' + tag + '></ul>'),
  '<ul><div style="display:flex"><section style="display:flow-root"><p style="margin:9px 0">XX</p></section><kbd><section style="display:flow-root;margin:0"><p style="margin:9px 0">XX</p></section></kbd></div></ul>',
  '<ul><section style="display:flow-root;position:absolute;left:0;top:0"><p style="margin:9px 0">XX</p></section></ul>',
  card('width:100px;list-style:disc;overflow:visible;margin:8px 30px', long),
  // 줄바꿈을 품은 요소가 있으면 그 여백과 테두리의 앞에 줄임표를 놓는다.
  ...['XX <b style="padding:0 19px 0 0;background-color:#90dbc7">XX<br></b>X', 'XX <b style="padding:0 0 0 19px;background-color:#90dbc7">XX<br></b>X', 'XX <b><kbd style="width:6px;height:9px"></kbd> <br>XX</b>', 'XX <b style="padding:0 9px"><b style="margin:0 5px">XX<br>X</b></b>', '<b style="border-left:3px solid #244878;margin:0 -4px">XX <br></b>X', '<b style="padding:0 7px"><br></b>X', '<em style="padding:0 7px"></em><br>X', 'XX <b style="padding:0 7px;font-size:14px"> <em style="padding:0 7px"></em> <br>X</b>']
    .flatMap(content => ['', ';direction:rtl', ';text-align:right'].map(style => card('width:100px;-webkit-line-clamp:1' + style, content))),
  // 잘리지 않고 넘친 줄에서도 줄임표 뒤에 숨긴 글자는 입력을 받지 않는다.
  card('width:110px;-webkit-line-clamp:2;white-space:nowrap;overflow:visible', '<br><b style="padding:0 0 0 12px;margin:0 0 0 8px;background-color:#a9d18e">XXXX XXX XX</b> <b style="padding:0 4px;border-left:3px solid #244878">XX X</b><br> <b style="">X XX XXX</b><b style="vertical-align:4px">XXXXXXXXXXXXXX</b><b style="border-left:3px solid #244878">XXXXXX</b> <b style="">XXXXXXXXXXXXXX</b>'),
  card('width:97px;-webkit-line-clamp:1;text-indent:14px;white-space:pre;overflow:visible', ' <b style="">XXXX XXX XX</b> <b style="padding:0 15px 0 0">XX X</b> <b style="background-color:#a9d18e">XXXX</b> <b style="padding:0 4px;background-color:#90dbc7">XX</b> <br> <b style="background-color:#a9d18e;border-left:3px solid #244878;vertical-align:4px">XX</b>'),
  // 양쪽 맞춤으로 늘린 공백의 너비가 소수이면 남은 자리를 내림한다.
  card('width:133px;-webkit-line-clamp:2;text-align:justify', ' <em style="padding:3px 9px"></em> <b style="border-left:3px solid #244878">XX X</b> <b style="padding:0 15px 0 0;vertical-align:4px">XXX</b> <b style="background-color:#90dbc7">X XX XXX</b><b style="margin:0 0 0 8px">X XX XXX</b> <b style="padding:0 4px"><b style="padding:2px 7px;margin:0 0 0 8px;background-color:#a9d18e">XXXXXXXXXXXXXX</b> <kbd style="width:25px;height:24px"></kbd></b>'),
  // 여백만 앞줄에 남긴 요소의 바깥 요소도 앞줄에서 시작한다.
  card('width:61px;-webkit-line-clamp:4', 'XX<b style="vertical-align:-3px">XX X</b> <b><b style="margin:0 5px"> <b>XXXXXXXXXXXX</b></b></b>'),
  ...['XX <b style="vertical-align:-3px"><b style="margin:0 5px">XXXXXX</b></b>', 'XX <b><b style="margin:0 5px">XXXXXX</b></b> <b style="vertical-align:-3px">X</b>', 'XX <b style="background-color:#a9d18e;vertical-align:6px"><b style="padding:0 0 0 5px;background-color:#90dbc7">XXXXXX</b> X</b>'].flatMap(content => ['', ';direction:rtl'].map(style => card('width:61px;-webkit-line-clamp:4' + style, content))),
  // 오른쪽에서 왼쪽으로 쓰는 줄의 끝에 남긴 공백이 뒤에 있는 배경을 글자 위로 끌어올리지 않는다.
  ...['', ';text-align:center'].map(style => card('width:133px;direction:rtl;white-space:pre-wrap' + style, ' <b style="vertical-align:4px">XXXX</b> <b>XX X</b><b style="background-color:#90dbc7">XX X</b>')),
  // 다른 배치 안에 놓인 상자
  ...['display:flex', 'display:flex;align-items:flex-start', 'display:flex;align-items:baseline', 'display:grid;grid-template-columns:70px 60px', 'display:grid;grid-template-columns:auto auto', 'display:flex;flex-direction:column;height:60px', 'width:130px'].map(style => '<ul><div style="' + style + '"><p style="font-size:20px;line-height:26px">X</p><section style="margin:0">' + long + '</section></div></ul>'),
  '<ul>X <kbd><section style="width:60px;margin:0;overflow:visible">' + words('XX XXX XX') + box(20) + words(' XXX XX XX') + '</section></kbd> X</ul>',
  ...['display:flex;align-items:last baseline', 'display:inline-flex', 'display:grid;width:max-content', 'display:grid;width:min-content', 'display:flex;flex-direction:column;width:min-content', 'display:flex;flex-wrap:wrap;width:90px'].map(style => '<ul><div style="' + style + '"><p>X<br>X<br>X</p><section style="margin:0;overflow:visible">' + words('XXX XX XXXX XXX XXXXX XX') + '</section><p>XX</p></div></ul>'),
  ...['', '-webkit-line-clamp:none', 'overflow:visible', '-webkit-line-clamp:none;overflow:visible', 'overflow:visible;display:block'].map(style => '<ul>X <kbd><section style="width:60px;margin:0;' + style + '">' + words('XX XXX XX XXX XX') + '</section></kbd> X</ul>'),
];

/** `display:flow-root`와 보통 블록을 겹치고 이어 놓은 카드. 위아래 여백을 어디까지 합치는지 확인한다. */
export function flowRootCards({ count = 90, seed = 20290402 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const colors = ['#ffe9a8', '#90dbc7', '#f4b183', '#a9d18e'];
  const block = depth => {
    const style = [
      'background-color:' + colors[depth], next() < 0.5 && 'display:flow-root',
      next() < 0.7 && 'margin:' + pick([3, 5, 8, 12, -4]) + 'px ' + pick([0, 4]) + 'px ' + pick([0, 4, 9, -3]) + 'px',
      next() < 0.12 && 'padding:' + pick(['2px 0 0', '0 0 3px']), next() < 0.08 && 'border-top:2px solid #244878', next() < 0.12 && 'height:' + pick([0, 6, 14]) + 'px',
      next() < 0.08 && 'min-height:9px', next() < 0.06 && 'overflow:hidden', next() < 0.05 && 'width:60px',
    ].filter(Boolean).join(';');
    const children = depth > 2 ? 0 : pick([0, 1, 1, 2, 3]);
    const content = children ? Array.from({ length: children }, () => block(depth + 1)).join('') : pick(['', '', 'XX']);
    return '<article style="' + style + '">' + content + '</article>';
  };
  return Array.from({ length: count }, () => '<ul><div style="margin:14px 0 0">' + Array.from({ length: pick([1, 2, 3]) }, () => block(0)).join('') + '<p>X</p></div></ul>');
}

/** 줄 수를 정한 카드. 방향과 정렬, 간격, 요소의 여백, 상자를 섞는다. */
export function clampedCards({ count = 220, seed = 20290401 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const letters = () => pick(['X', 'XX', 'XXX', 'XXXX', 'XX X', 'XXXXXX', 'X XX XXX', 'XXXX XXX XX', 'XXXXXXXXXXXXXX']);
  const style = values => ' style="' + values.filter(Boolean).join(';') + '"';
  const edges = () => [
    next() < 0.3 && 'padding:' + pick(['0 4px', '2px 7px', '0 0 0 12px', '0 15px 0 0']),
    next() < 0.15 && 'margin:' + pick(['0 5px', '0 0 0 8px', '0 -4px']),
    next() < 0.35 && 'background-color:' + pick(['#90dbc7', '#a9d18e']),
    next() < 0.1 && 'border-left:3px solid #244878',
  ];
  const item = depth => {
    const kind = next();
    if (kind < 0.7) return '<b' + style([...edges(), next() < 0.08 && 'text-decoration:underline', next() < 0.08 && 'vertical-align:' + pick(['4px', '-3px']), next() < 0.08 && 'font-size:14px']) + '>' + letters() + '</b>';
    if (kind < 0.82) return '<kbd' + style(['width:' + pick([6, 14, 25, 48, 90]) + 'px', 'height:' + pick([5, 9, 13, 24]) + 'px', next() < 0.25 && 'margin:' + pick(['0 4px', '0 0 0 7px'])]) + '></kbd>';
    if (kind < 0.87) return '<em' + style(['padding:' + pick(['0 5px', '3px 9px'])]) + '></em>';
    if (kind < 0.93) return '<br>';
    return depth < 2 ? '<b' + style(edges()) + '>' + run(depth + 1, 3) + '</b>' : letters();
  };
  const run = (depth, most) => Array.from({ length: 1 + Math.floor(next() * most) }, () => pick(['', ' ', ' ']) + item(depth)).join('');
  const section = () => card([
    'width:' + pick([44, 61, 80, 97, 110, 133]) + 'px', '-webkit-line-clamp:' + pick([1, 1, 2, 2, 3, 4]), next() < 0.2 && 'direction:rtl', next() < 0.2 && 'text-align:' + pick(['center', 'right', 'justify']),
    next() < 0.1 && 'letter-spacing:' + pick(['3px', '-1px']), next() < 0.12 && 'text-indent:' + pick(['14px', '-6px']), next() < 0.15 && 'padding:' + pick(['3px 9px', '0 0 12px', '7px 0 0']),
    next() < 0.12 && 'white-space:' + pick(['nowrap', 'pre', 'pre-wrap', 'pre-line']), next() < 0.15 && 'text-overflow:ellipsis', next() < 0.08 && 'text-decoration:underline', next() < 0.1 && 'line-height:' + pick([9, 21]) + 'px',
    next() < 0.25 && 'overflow:visible', next() < 0.12 && pick(['height:40px', 'min-height:50px', 'max-height:24px']), next() < 0.08 && 'overflow-wrap:' + pick(['anywhere', 'break-word']),
  ].filter(Boolean).join(';'), run(0, 9));
  return [...Array.from({ length: count }, section), ...rareCards];
}
