import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:22px 20px;box-sizing:border-box;list-style:none;width:160px;height:120px}body{margin:0}'
  + 'body,section,article,p,b,em,kbd,button{font:10px/16px Ahem}section,article,p{margin:0;color:#142a46}kbd{display:inline-block}button{display:block;margin:0;padding:0;border:0;background-color:#a9d18e;color:#142a46}';

const looks = ['solid', 'solid', 'solid', 'double', 'dashed', 'dotted', 'groove', 'ridge', 'inset', 'outset'];
const colors = ['#c9507a', '#244878', '#2f855a', 'rgb(201 80 122 / .5)', 'rgb(36 72 120 / .6)'];
const fills = ['#ffe9a8', '#90dbc7', '#a9d18e', '#f4b183', '#bee3f8'];
const list = values => values.filter(Boolean).join(';');

/** 상자 하나의 너비와 거리, 모서리, 테두리를 섞은 카드 */
function shapes(count, next) {
  const pick = values => values[Math.floor(next() * values.length)];
  const shape = () => {
    const look = pick(looks);
    // 둥근 점선과 아주 작은 입체 선은 곡선에서 섞인 픽셀이 테두리와 똑같이 조금 다르다. 테두리와 같은지는 따로 확인한다.
    const isDashed = /da|do(?!u)/.test(look);
    const isPlain = /solid|double/.test(look);
    const radii = ['4px', '12px', '50%', '18px 3px', '0 14px 0 6px', '20px / 8px', '1px'];
    return { look, radius: next() < 0.5 && !isDashed && 'border-radius:' + pick(radii), sizes: isPlain ? [[0, 18, 41, 72, 95.5], [0, 9, 26, 43, 50.25]] : [[41, 72, 95.5], [26, 43, 50.25]],
      offsets: isPlain ? [1, 2, 3, 5, 8, 2.5, 0.75, -1, -2, -4, -7.5, -15, -40] : [1, 2, 3, 5, 8, 2.5, 0.75, -1, -2, -4] };
  };
  return Array.from({ length: count }, () => {
    const { look, radius, sizes, offsets } = shape();
    return '<ul><section style="' + list([
    'width:' + pick(sizes[0]) + 'px', 'height:' + pick(sizes[1]) + 'px', next() < 0.3 && 'margin:' + pick(['3.5px 4.25px', '1px 0 0 2.75px']),
    'background-color:' + pick(fills), next() < 0.3 && 'border:' + pick(['3px solid #244878', '2px solid #c9507a']),
    radius,
    'outline:' + pick([1, 2, 3, 4, 5, 6, 9, 1.5, 2.25, 0.4, 'thin', 'medium', 'thick']).toString().replace(/[\d.]+$/, '$&px') + ' ' + look + ' ' + pick(colors),
    next() < 0.6 && 'outline-offset:' + pick(offsets) + 'px',
  ]) + '"></section></ul>';
  });
}

/** 겹친 상자와 글, 아우트라인을 그리는 순서를 섞은 카드 */
function orders(count, next) {
  const pick = values => values[Math.floor(next() * values.length)];
  const outline = () => 'outline:' + pick([2, 3, 5]) + 'px solid ' + pick(colors) + (next() < 0.3 ? ';outline-offset:' + pick([2, -3]) + 'px' : '');
  const node = (depth, isItem) => {
    const own = [
      next() < 0.55 && outline(), next() < 0.6 && 'background-color:' + pick(fills), next() < 0.4 && 'margin:' + pick(['-5px 0 0', '4px 6px', '-3px -7px', '0 0 -6px 9px']),
      next() < 0.25 && 'position:relative' + pick(['', '', ';z-index:0', ';z-index:1', ';z-index:-1']), next() < 0.1 && 'opacity:.6', next() < 0.15 && 'overflow:hidden', next() < 0.15 && 'border-radius:7px',
      isItem && 'width:' + pick([24, 38, 51]) + 'px',
    ];
    const kind = next();
    if (depth > 2 || kind < 0.35) return '<p style="' + list([...own, 'height:' + pick([12, 16, 21]) + 'px']) + '">' + pick(['XX', 'XXXX', '', 'X X']) + '</p>';
    if (kind < 0.5) return '<p style="' + list(own) + '">XX<kbd style="' + list([outline(), 'width:' + pick([12, 25]) + 'px;height:9px', 'background-color:' + pick(fills), next() < 0.4 && 'margin:0 -4px']) + '"></kbd>XX</p>';
    const isFlex = kind < 0.68;
    return '<section style="' + list([...own, isFlex && 'display:flex']) + '">' + Array.from({ length: 1 + Math.floor(next() * 3) }, () => node(depth + 1, isFlex)).join('') + '</section>';
  };
  return Array.from({ length: count }, () => '<ul>' + node(0, false) + node(0, false) + '</ul>');
}

/** 줄 안의 요소를 두른 카드. 여러 줄에 걸치거나 다른 요소와 상자를 품는다. */
function lines(count, next) {
  const pick = values => values[Math.floor(next() * values.length)];
  const run = depth => Array.from({ length: 1 + Math.floor(next() * (depth ? 3 : 4)) }, () => {
    const kind = next();
    if (kind < 0.35) return pick(['XX', 'XXX', 'XX XX', 'X XXXX', ' ']);
    if (kind < 0.45) return '<kbd style="width:' + pick([8, 21]) + 'px;height:' + pick([6, 13, 27]) + 'px;background-color:' + pick(fills) + (next() < 0.3 ? ';margin:3px 4px' : '') + '"></kbd>';
    if (kind < 0.5) return '<br>';
    return '<b style="' + list([
      next() < 0.6 && 'outline:' + pick([1, 2, 3]) + 'px ' + pick(['solid', 'solid', 'solid', 'double']) + ' ' + pick(colors), next() < 0.25 && 'outline-offset:' + pick([1, 3, -2]) + 'px',
      next() < 0.5 && 'background-color:' + pick(fills), next() < 0.35 && 'padding:' + pick(['0 5px', '4px 0', '3px 7px']), next() < 0.15 && 'margin:0 6px', next() < 0.12 && 'font-size:' + pick([8, 14]) + 'px',
      next() < 0.1 && 'vertical-align:' + pick(['5px', '-4px']),
    ]) + '">' + (depth < 2 ? run(depth + 1) : pick(['XX', 'XXXX', ''])) + '</b>';
  }).join(pick(['', ' ']));
  return Array.from({ length: count }, () => '<ul><p style="' + list(['width:' + pick([60, 84, 110]) + 'px', next() < 0.2 && 'direction:rtl', next() < 0.2 && 'line-height:26px', next() < 0.15 && 'text-align:center', next() < 0.15 && 'overflow:hidden']) + '">' + run(0) + '</p></ul>');
}

/** 줄임 속성과 여러 요소에서 쓰는 방법 */
export const useCards = [
  // 선만 있는 요소도 상자를 만들어, 배율이 있는 화면에서 글자의 줄이 상자를 따라간다.
  '<section style="width:44px;margin:-2px 0 0 -8px;padding:3px 9px;line-height:9px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;background-color:#ffe9a8"><b style="outline:1px solid transparent">X XX XXX</b> <kbd style="width:48px;height:13px"></kbd></section>',
  // 안쪽 선이 상자의 가운데에서 멈추면 모서리도 그만큼만 옮긴다.
  '<section style="width:95px;height:9px;background-color:#a9d18e;border-radius:20px / 8px;outline:9px solid #2f855a;outline-offset:-7px"></section>',
  ...['5px groove', '4px inset', '3px solid', '4px ridge currentcolor', 'thin solid #c9507a', '0 solid #c9507a', '3px none #c9507a', '5px outset', '3px double'].map(outline => '<section style="width:60px;height:24px;color:#c9507a;background-color:#ffe9a8;outline:' + outline + '"></section>'),
  '<section style="width:60px;height:24px;outline-style:solid"></section>',
  '<section style="width:60px;height:24px;outline-width:9px;outline-color:#c9507a"></section>',
  '<section style="width:60px;height:24px;visibility:hidden;outline:3px solid #c9507a"><p style="visibility:visible;width:20px;height:9px;outline:2px solid #244878"></p></section>',
  '<p style="width:60px;visibility:hidden">X<b style="outline:3px solid #c9507a">X<b style="visibility:visible;outline:2px solid #244878">X</b></b></p>',
  '<p style="width:60px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">XX<b style="outline:2px solid #c9507a;outline-offset:-2px">XXXXXXXX</b></p>',
  '<p style="width:60px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">XX<kbd style="width:60px;height:9px;outline:2px solid #c9507a;outline-offset:-2px"></kbd></p>',
  '<p style="width:60px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">XX<b style="outline:2px solid #c9507a;outline-offset:-1px">X<kbd style="width:60px;height:9px"></kbd></b></p>',
  '<button style="width:60px;height:24px;outline:3px solid #c9507a;outline-offset:2px">XX</button>',
  '<article style="display:flex;outline:2px solid #c9507a">XX</article>',
  '<hr style="width:60px;margin:0;outline:2px solid #c9507a">',
  ...['border-radius:6px', 'outline-style:dashed', 'outline-style:dotted', 'outline-style:groove;outline-width:4px', 'border-radius:50%;outline-offset:3px'].map(style => '<p>X <b style="outline:2px solid #c9507a;' + style + '">XXX</b> X</p>'),
  '<p>X<b style="outline:2px solid #c9507a"></b>X</p>',
  '<p>X<b style="outline:2px solid #c9507a;padding:0 4px"></b>X</p>',
  '<p>X<b style="outline:2px solid #c9507a"><br></b>X</p>',
  '<p>X<b style="outline:2px solid #c9507a">X<br>X</b>X</p>',
  '<p>X<b style="outline:2px solid #c9507a;outline-offset:-3px">X XX</b>X</p>',
  '<section style="position:relative;width:60px;height:40px"><p style="position:absolute;left:10px;top:8px;width:20px;height:9px;outline:3px solid #c9507a"></p></section>',
  '<section style="width:60px;height:40px;overflow:hidden;border-radius:14px;background-color:#ffe9a8"><p style="width:60px;height:40px;outline:4px solid #c9507a;outline-offset:-4px"></p></section>',
  '<section style="width:60px;height:40px;opacity:.5;outline:4px solid #c9507a"><p style="width:70px;height:20px;background-color:#244878"></p></section>',
  '<section style="width:60px;height:20px;outline:4px solid #c9507a;box-shadow:0 0 0 7px #244878"></section>',
  '<p style="outline:3px solid #c9507a"><b style="text-decoration:underline;outline:1px solid #244878">XX X</b></p>',
  '<ol style="margin:0;padding:0 0 0 20px"><li style="outline:2px solid #c9507a;height:16px"></li></ol>',
].map(card => '<ul>' + card + '</ul>');

export function outlineCards({ counts = [260, 200, 200], seed = 20290601 } = {}) {
  const next = generator(seed);
  return [shapes, orders, lines].map((make, i) => make(counts[i], next));
}
