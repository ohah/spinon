import { generator } from './flex-tree-samples.mjs';

/** `em`은 글이 없는 요소, `span`은 글과 요소를 감싸는 인라인 요소, `i`는 글 사이의 상자이다. */
export const emptyStyleSheet = 'body{margin:0;color:#142a46}body,section,span,em,i{font:10px/10px Ahem}section{margin:0 0 7px;background-color:#ffe9a8}span{background-color:#d5dde5}em{background-color:#f4b183}i{display:inline-block;background-color:#90dbc7}';

const empty = (style = '', content = '') => '<em style="' + style + '">' + content + '</em>';
const wrap = (style, content) => '<span style="' + style + '">' + content + '</span>';
const atom = (width, height = 5) => '<i style="width:' + width + 'px;height:' + height + 'px"></i>';
const [flat, wide, narrow, blank] = [empty(), empty('padding:0 6px'), empty('padding:0 3px'), empty('padding:0 6px', ' ')];
/** 줄의 끝과 너비, 겹친 요소마다 규칙을 하나씩 담은 문단. 앞은 문단의 스타일이고 너비가 없으면 100px이다. */
const rareParagraphs = [
  // 요소만 있는 문단과 마지막 줄. 가로로 여백이나 테두리가 있어야 줄이 생긴다.
  ...[flat, wide, empty('margin:4px 0'), empty('padding:3px 0'), empty('line-height:30px'), empty('margin:0 -3px;padding:0 3px'), flat + ' ' + flat, wrap('', flat), wrap('padding:0 2px', flat), wrap('padding-left:4px', flat)]
    .flatMap(item => [item, item + '<br>X', 'X<br>' + item, 'X<br>' + item + ' X', 'X ' + item].map(content => ['', content])),
  ...['<br> ', '<br>' + flat, '<br> ' + flat, ' <br>' + empty('', ' ')].map(content => ['', 'XX' + wrap('padding:0 20px', content) + flat]),
  ...['padding:0 0 0 3px', 'padding:0 3px 0 0'].flatMap(style => ['', 'direction:rtl'].map(own => [own, 'XX' + wrap(style, '<br>' + flat)])),
  ['width:max-content;text-indent:12px', flat], ['width:min-content;text-indent:-12px', flat], ['width:min-content;text-indent:12px', ' '],
  // 공백 뒤의 요소는 넘친 채로 줄에 남고 낱말에 붙은 요소는 낱말과 함께 넘어간다.
  ...['XXXXX XXX', 'XXXXX XXXX', 'XXXXXXXXXXXX'].flatMap(word => [' ', ''].flatMap(space => ['', ' ', ' X', 'X', '<br>X', ' <br>X'].flatMap(rest => [wide, blank, narrow + narrow + narrow].map(item => ['', word + space + item + rest])))),
  // 다음 낱말까지 이어지는 요소의 안에 있으면 그 낱말과 함께 넘어간다. 앞의 공백이 줄 밖으로 나갔으면 남는다.
  ...['XXXXXXX', 'XXXXXXXX', 'XXXXXXXXX', 'XXXXXXXXXX'].flatMap(word => ['', 'padding:0 6px'].flatMap(style => [wide, flat + wide, wide + ' ' + narrow, blank, wide + wrap('padding:0 1px', narrow)].map(item => ['', word + ' ' + wrap(style, item + 'XXXX')]))),
  ['', 'XXXXXXXXX' + wrap('padding:0 6px 0 0', 'X ') + wrap('', wide + 'XXXX')],
  // 끝나는 여백도 앞의 빈 요소를 따라간다.
  ...['XXXXX XXXX ' + flat, 'XXXXX XXXX' + flat, 'XXXXX XXXX ' + flat + ' '].flatMap(content => ['', 'X', ' X', '<br>X'].map(rest => ['', wrap('padding:0 12px 0 0', content) + rest])),
  // 오른쪽에서 왼쪽으로 쓰는 줄에서 줄바꿈 문자는 앞의 요소보다 왼쪽에 있다.
  ...['XXX' + wide + wrap('padding:0 0 0 6px', '<br> ') + ' ', 'XXX' + wrap('padding:0 20px 0 0', ' ' + wide + '<br> '), wide + ' ' + wrap('padding:0 20px 0 0', '<br> XX')].map(content => ['direction:rtl', content]),
  // 상자 뒤의 요소는 상자와 함께 남고, 줄을 넘었으면 강제 줄바꿈만 다음 줄로 넘어간다.
  ...['', 'white-space:nowrap', 'white-space:pre-line'].flatMap(style => [wide, narrow, ' ' + wide + ' ', wide + flat, wrap('padding:0 1px', wide)].flatMap(item => ['', 'X', '<br>X'].map(rest => [style, 'XXXXXX ' + atom(24) + item + rest]))),
  ...[atom(120), atom(94)].flatMap(box => [flat, wide].flatMap(item => ['X', '<br>X'].map(rest => ['', box + item + rest]))),
  ...['X', ' XXXXXXXXXXXX', '<br>'].map(rest => ['', 'XXXXXX ' + atom(24) + wrap('padding:0 4px', wide + rest)]),
  // 낱말 안에서도 나누는 문단
  ...['overflow-wrap:anywhere', 'overflow-wrap:break-word', 'word-break:break-all'].flatMap(style => ['XXXXXXXXXX' + wide, 'XXXXXXXXXX ' + wide, 'XX XXXXXXX' + wide, 'XXXXXXXXXXXXXXX' + wide].flatMap(content => ['', 'X', ' X', '<br>X'].map(rest => [style, content + rest]))),
  // 가장 좁은 너비는 노드의 가장 긴 낱말에 뒤의 요소를 더해서 잰다.
  ...['XX. X ', 'XX. X', 'X XX. X ', flat + 'X XX. X ', wide + 'XX. X ', atom(5) + ' X XX. X ', wrap('padding:0 0 0 6px', 'XX. X '), wrap('padding:0 6px 0 0', 'XX. X '), 'XX. X' + wrap('padding:0 6px', ' '), 'X<br>XX. X ']
    .flatMap(content => [wide, wide + 'X', wide + ' X', wide + '<br>X', wide + ' ' + wide, empty('margin:0 -5px'), wrap('padding:0 6px', wide + 'X'), wrap('padding:0 6px', '<br>X')].map(rest => ['width:min-content', content + rest])),
  ...['text-indent:12px', 'overflow-wrap:anywhere', 'word-break:break-all', 'white-space:nowrap'].map(style => ['width:min-content;' + style, 'XXX XX. X ' + wide]),
  // 공백 없이 줄을 나눌 수 있는 자리에 있는 요소. 붙임표로 끝난 낱말이 혼자서 줄을 넘으면 Chrome과 다르므로 넣지 않는다.
  ...['min-content', '60px', '90px', '100px'].flatMap(width => ['XX-', 'XXXXXX-'].filter(word => width !== '60px' || word === 'XX-').flatMap(word => [wide + 'XX', flat + 'XX', wrap('padding:0 6px', wide + 'XX'), wrap('', wide + 'XXXX'), wrap('', wide) + 'XX'].map(content => ['width:' + width, word + content]))),
  // 자리를 맞추는 문단과, 오른쪽에서 왼쪽으로 쓰는 문단의 순서
  ...['', 'direction:rtl'].flatMap(style => ['justify', 'center', 'right'].flatMap(align => ['XX ' + wide + ' XX ' + narrow + 'XXXX', wide + ' XX XX' + narrow + ' ' + wide, 'X ' + wide + narrow + ' ' + atom(8) + narrow + 'XX XXXX'].map(content => [style + ';text-align:' + align, content]))),
  // 끝나는 여백까지 더해 줄을 넘은 글 뒤에서는 다음 낱말까지 이어지는 요소도 그 줄에서 시작한다. 공백뿐인 요소의 여백은 세지 않는다.
  ...[12, 20].flatMap(end => [wrap('padding:0 ' + end + 'px 0 0', 'XXXXXXXX '), 'XXXXXXXX' + wrap('padding:0 ' + end + 'px 0 0', ' ')].flatMap(word => ['', 'padding:0 6px'].map(style => ['', word + wrap(style, wide + 'XXXX')]))),
  // 빈 요소 다음에 시작하는 요소와, 줄을 넘은 상자 뒤에서 공백으로 시작하는 요소
  ...['XXXX', 'XXXXXX', 'XXXXXXX'].map(word => ['', word + ' ' + wrap('', wide + wrap('padding:0 6px', wide + 'XXX XX'))]),
  ...['', ' '].map(space => ['', atom(94) + wide + ' ' + wrap('', space + wide + 'XX') + 'X']),
  ...[' XX', ' XX XX'].map(content => ['', 'XXXXXX ' + atom(24) + wide + wrap('line-height:20px', content) + 'X']),
  // 상자의 바로 뒤에서 끝나는 음수 여백만큼은 상자가 줄을 넘어도 들어간다.
  ...[empty('margin:0 -6px 0 0'), ' ' + empty('margin:0 -6px 0 0'), empty('margin:0 3px 0 0') + empty('margin:0 -6px 0 0'), empty('margin:0 -2px 0 0')].flatMap(item => ['', 'X', ' X', '<br>X', atom(5)].map(rest => ['', 'XXXXXX ' + atom(33) + item + rest])),
  ...[atom(33), atom(33) + ' ', atom(20) + atom(13), wrap('margin:0 3px 0 0', atom(33))].flatMap(content => ['', 'X', ' X'].map(rest => ['', wrap('margin:0 -6px 0 0', 'XXXXXX ' + content) + rest])),
  // 공백뿐인 요소의 끝나는 여백이 넘치면 앞의 낱말과 함께 넘어간다.
  ...['XX', 'XXX', 'XXXX'].flatMap(word => ['0 6px', '0 12px 0 0'].flatMap(padding => ['X', ' X', '<br>X'].map(rest => ['', 'XXXXX ' + word + wrap('padding:' + padding, ' ') + rest]))),
  // 접힌 공백만 있는 요소는 줄의 끝에서도 양쪽 여백을 함께 남긴다.
  ...['XXXXXXXXX', 'XX XXXXXXXXX', 'XXXXXX ' + atom(24)].flatMap(content => ['0 20px', '0 5px 0 20px', '0 0 0 20px'].flatMap(padding => ['X', ' X', '<br>X'].map(rest => ['', content + wrap('padding:' + padding, ' ') + rest]))),
  // 글이 없는 요소를 감싼 요소의 높이는 줄의 끝을 정하는 데 쓰고, 글이 없는 요소의 높이는 쓰지 않는다.
  ...['', ' '].flatMap(space => ['top', 'bottom'].map(align => ['', wrap('border:0 solid #142a46;border-width:9px 0 3px', empty('vertical-align:' + align, space)) + 'X'])),
  ...['border-top:3px solid #142a46', 'border-bottom:3px solid #142a46'].flatMap(style => ['top', 'bottom'].map(align => ['', 'X' + empty('vertical-align:' + align) + wrap(style, flat) + empty(style)]).concat([['', 'X ' + empty('vertical-align:top') + wrap(style, flat) + ' XXXXXXXXX']])),
  // 줄의 끝에 맞춘 요소가 있으면 테두리가 있는 요소의 높이도 줄의 끝을 정하는 데 쓴다.
  ...['border-top:3px solid #142a46', 'border-top:10px solid #142a46', 'border-bottom:3px solid #142a46', 'border:3px solid #142a46', 'padding:9px 0'].flatMap(style => ['top', 'bottom'].flatMap(align =>
    [wrap(style, 'X' + empty('vertical-align:' + align)), empty(style + ';vertical-align:4px') + 'X' + empty('vertical-align:' + align), wrap('vertical-align:' + align, empty(style + ';vertical-align:4px') + 'X') + 'X'].map(content => ['', content]))),
  // 여백이 없는 요소로 시작하는 낱말도 가장 긴 낱말이면 뒤의 요소를 더한다.
  ...[flat, flat + ' ', wrap('', flat), wide].flatMap(lead => ['XXX X', 'XXX X '].map(word => ['width:min-content', lead + word + wide])),
  // 양쪽 맞춤에서 줄 끝의 요소는 공백으로 세지 않는다.
  ...['', 'direction:rtl;'].flatMap(style => [flat, wide + wide].map(item => [style + 'text-align:justify', item + ' XX XX ' + item + ' XXXXXX'])),
  // 나누지 않는 문단에서는 여백이 넘쳐도 요소를 옮기지 않는다.
  ...['XXXXXX' + atom(55) + wrap('', ' XXX' + wrap('margin:0 -6px 0 0', atom(8) + 'XXXXXX ') + ' '), 'XXX X' + atom(103) + wrap('padding:0 0 0 6px', ' ' + empty('margin:0 -3px') + atom(8) + atom(94) + ' ')].map(content => ['white-space:nowrap', content]),
  // 강제 줄바꿈 앞에서 시작하는 여백이 넘치면 앞의 낱말과 함께 넘어가고, 낱말이 하나이면 넘친 채로 남는다.
  ...['XX XXXXXX', 'XX XXXXXX ', 'XXXXXXXXX', 'XXXXXXXXX '].flatMap(word => ['padding:0 0 0 20px', 'padding:0 20px'].flatMap(style => ['<br>', '<br>X'].map(content => ['', word + wrap(style, content)]))),
  // 숨기거나 자리를 벗어난 자식만 있는 요소
  ...['display:none', 'position:absolute;width:5px;height:5px'].flatMap(style => ['', 'X'].flatMap(rest => ['', ' '].map(space => ['', 'X' + empty('padding:0 6px', space + '<i style="' + style + '"></i>') + rest]))),
  // 안에 든 요소의 바깥 여백이 음수이면 너비가 0보다 작아지지 않는다.
  ...['', 'padding:0 1px', 'border:2px solid #142a46'].map(style => ['', 'XX' + wrap(style, empty('margin:0 -3px')) + 'X']),
].map(([style, content]) => '<section style="' + (style.includes('width') ? style : 'width:100px;' + style) + '">' + content + '</section>');

/** 글이 없는 요소를 글과 상자 사이에 섞은 문단 */
export function emptyParagraphs({ count = 600, seed = 20290110 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const words = () => pick(['X', 'XX', 'XXX', 'XX X', 'XXXX', 'X XX XXX', 'XX.', 'XXXXX', 'XXXXXXXX']);
  const space = () => pick(['', '', ' ', ' ', '  ']);
  const edges = () => [
    next() < 0.45 && 'padding:' + pick(['0 4px', '3px', '0 0 0 6px', '2px 5px', '0 20px', '4px 0']),
    next() < 0.25 && 'margin:' + pick(['0 4px', '0 0 0 7px', '0 3px 0 0', '5px 0', '0 -3px']),
    next() < 0.2 && pick(['border:2px solid #142a46', 'border-left:3px solid #244878']),
  ];
  const metrics = () => [
    next() < 0.12 && 'line-height:' + pick(['18px', '4px']),
    next() < 0.1 && 'font-size:20px',
    next() < 0.12 && 'vertical-align:' + pick(['middle', 'top', 'bottom', '4px', 'super']),
  ];
  const attribute = styles => ' style="' + styles.filter(Boolean).join(';') + '"';
  const empty = () => '<em' + attribute([...edges(), ...metrics()]) + '>' + (next() < 0.15 ? ' ' : '') + '</em>';
  const inline = depth => {
    const kind = next();
    if (kind < 0.42) return words();
    if (kind < 0.74) return empty();
    if (kind < 0.8) return '<br>';
    if (kind < 0.88) return '<i' + attribute(['width:' + pick(['8px', '24px', '55px']), 'height:' + pick(['5px', '14px'])]) + '></i>';
    return depth < 2 ? '<span' + attribute([...edges(), ...(next() < 0.3 ? metrics() : [])]) + '>' + run(depth + 1, 3) + '</span>' : words();
  };
  const run = (depth, most) => Array.from({ length: 1 + Math.floor(next() * most) }, () => space() + inline(depth)).join('') + space();
  const paragraph = () => '<section' + attribute([
    'width:' + pick(['60px', '90px', '120px', '183px', 'max-content', 'min-content', 'fit-content']),
    next() < 0.3 && 'text-align:' + pick(['center', 'right', 'justify']), next() < 0.1 && 'text-indent:12px',
    next() < 0.15 && 'white-space:' + pick(['nowrap', 'pre-line']), next() < 0.1 && 'line-height:16px', next() < 0.1 && 'letter-spacing:2px',
    next() < 0.1 && 'direction:rtl', next() < 0.06 && 'overflow-wrap:anywhere', next() < 0.06 && 'word-break:break-all',
  ]) + '>' + run(0, 7) + '</section>';
  const paragraphs = Array.from({ length: count }, paragraph);
  return [...paragraphs, ...rareParagraphs];
}

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. `em`은 글이 없는 요소이고 `b`는 그것을 감싸는 인라인 요소이다. */
const colors = { section: '#ffe9a8', em: '#f4b183', b: '#d5dde5', kbd: '#90dbc7' };
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0;color:#142a46}body,section,em,b,kbd{font:10px/10px Ahem}section{margin:0}kbd{display:inline-block}'
  + Object.entries(colors).map(([tag, color]) => tag + '{background-color:' + color + '}').join('');
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/underline|line-through/.test(html)).slice(0, 80);

/** 글이 없는 요소의 음수 여백 때문에 글자가 줄의 밖으로 나가는 카드. 밖에서도 글자가 입력을 받는다. */
const rareCards = [['', empty('margin:0 0 0 -9px') + 'XXX'], ['text-align:right', 'XXX' + empty('margin:0 -9px 0 0')], ['direction:rtl', empty('margin:0 -9px 0 0') + 'XXX']]
  .map(([style, content]) => '<ul><section style="width:70px;margin:20px 28px;' + style + '">' + content + '</section></ul>');

/** 글이 없는 요소가 앞뒤의 줄과 겹치는 카드. 그리는 순서와 입력을 받는 요소를 비교한다. 너비가 음수인 상자는 다루지 않는다. */
export function emptyCards({ count = 200, seed = 20290111 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const words = () => pick(['X', 'XX', 'XXX', 'XX X', 'X XX']);
  const space = () => pick(['', '', ' ']);
  const edges = () => [
    'padding:' + pick(['3px', '0 6px', '8px 4px', '0 14px', '12px 0 0 9px', '0']),
    next() < 0.4 && 'margin:' + pick(['0 4px', '0 -5px', '0 0 0 -9px', '0 -7px 0 3px']),
    next() < 0.35 && pick(['border:2px solid #142a46', 'border-left:5px solid #c9507a', 'border-top:3px solid #142a46', 'border-bottom:4px solid #2f855a']),
    next() < 0.25 && 'vertical-align:' + pick(['middle', 'top', '5px', '-6px']),
    next() < 0.08 && 'visibility:hidden',
  ];
  const style = values => ' style="' + values.filter(Boolean).join(';') + '"';
  const item = depth => {
    const kind = next();
    if (kind < 0.35) return words();
    if (kind < 0.75) return '<em' + style(edges()) + '>' + (next() < 0.1 ? ' ' : '') + '</em>';
    if (kind < 0.85 || depth === 2) return '<kbd' + style(['width:' + (13 + Math.floor(next() * 20)) + 'px', 'height:' + (4 + Math.floor(next() * 24)) + 'px', next() < 0.4 && 'margin:' + pick(['0 -6px', '-5px 0', '0 0 -7px'])]) + '></kbd>';
    return '<b' + style([...edges(), next() < 0.25 && 'text-decoration:' + pick(['underline', 'line-through'])]) + '>' + run(depth + 1, 3) + '</b>';
  };
  const run = (depth, most) => Array.from({ length: 1 + Math.floor(next() * most) }, () => space() + item(depth)).join('') + space();
  const card = () => '<ul><section' + style([
    'width:' + pick(['70px', '100px', '130px']), 'margin:' + pick(['20px 8px', '14px 14px']),
    next() < 0.3 && 'line-height:' + pick(['16px', '7px']), next() < 0.25 && 'text-align:' + pick(['center', 'right', 'justify']),
    next() < 0.12 && 'overflow:hidden', next() < 0.1 && 'direction:rtl', next() < 0.12 && 'text-decoration:underline',
  ]) + '>' + run(0, 8) + '</section></ul>';
  // 오른쪽에서 왼쪽으로 쓰는 줄에서 나뉜 요소에 밑줄이 있으면 Chrome은 위쪽 여백을 빼먹은 자리에 긋는다.
  const cards = Array.from({ length: count * 2 }, card).filter(html => !/direction:rtl.*text-decoration/.test(html));
  return [...cards.slice(0, count), ...rareCards];
}
