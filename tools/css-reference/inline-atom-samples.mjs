import { generator } from './flex-tree-samples.mjs';

/** 가로 16, 세로 10인 PNG */
export const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';
/** 두 화면에서 함께 쓰는 스타일. `i`, `b`, `u`는 글 사이에 놓는 상자이고 `span`은 상자를 감싸는 인라인 요소이다. */
export const styleSheet = 'body{margin:0;color:#142a46}body,section,span,i,b,u,button{font:10px/10px Ahem;text-decoration:none}section{margin:0 0 7px;background-color:#ffe9a8}'
  + 'i{display:inline-block;background-color:#90dbc7}b{display:inline-flex;background-color:#f4b183}u{display:inline-grid;background-color:#a9d18e}span{background-color:#d5dde5}button{border:0;padding:0;border-radius:0;color:#142a46;background-color:#b4a7d6}';

/** 줄에서 위아래로 옮긴 문단에 더하는 스타일. 글자의 너비에 소수가 생기지 않게 한다. */
const smallText = 'sub,sup{font:8px/10px Ahem}';
export const alignStyleSheet = styleSheet + smallText;

const thin = '<i style="width:30px;height:5px"></i>';
/** 상자의 바로 앞이나 뒤에 놓은 글자. 너비를 잴 때와 줄을 나눌 때 상자와 떼는지가 다르다. */
const besideBoxes = ['\u00a0', '\u2007', '\u2011', '\u2060', '\u200d', '(', '[', '{', '"', '“', '”', '‘', '’', '«', '»', '‹', '›', '¿', '¡', '-', '—', '/', '.', ',', '!', ')', '%', '$', '…', ':', '1', '( ', ' \u00a0', '\u00a0 ', '\u200b']
  .flatMap(mark => [['min-content', 'XX' + mark + thin], ['min-content', thin + mark + 'XX'], ['45px', 'XX' + mark + thin], ['45px', thin + mark + 'XX']])
  .map(([width, content]) => '<section style="width:' + width + '">' + content + '</section>');

const padded = '<span style="padding:0 4px">';
/** 드물게 만나는 규칙을 하나씩 담은 문단 */
const rareParagraphs = [
  ...besideBoxes,
  // 여백의 뒤가 공백뿐인 텍스트 노드이면 하나뿐인 낱말 뒤에 여백이 넘친 채로 남는다.
  ...[' <i style="width:20px;height:5px"></i></span>', ' XX</span>', ' </span>XX', ' <span style=""> XX</span></span>'].flatMap(rest => ['XXXX', 'XX XXXX'].flatMap(word =>
    [1, 4, 6].map(room => '<section style="width:' + (word.length * 10 + room) + 'px">' + word + padded + rest + '</section>'))),
  // 비어 있는 상자만 다음 줄로 넘어간다.
  '<section style="width:60px">XX <i style="width:30px;height:9px"></i>' + padded + '<i style="height:16px"></i></span></section>',
  '<section style="width:97px">' + padded + 'XXXX <i style="width:40px;height:9px"></i><i style="height:16px"></i></span></section>',
  // 닫는 여백 때문에 넘친 상자 뒤에서도 공백으로 시작하는 요소는 다음 줄에서 시작한다.
  '<section style="width:100px">' + padded + '<i style="width:94px;height:9px"></i></span> ' + padded + ' <i style="width:5px;height:5px"></i></span></section>',
  // 안쪽에 넘친 내용을 자르는 블록이 있으면 그 블록의 아래쪽 끝을 기준선으로 쓴다.
  '<section style="width:200px"><i>X<p style="margin:0;overflow:hidden;padding-bottom:5px">X</p></i>XX</section>',
  '<section style="width:100px">XX<i><p style="margin:0;display:flex;width:10px">X X X</p></i></section>',
  '<section style="width:100px">XX<button style="width:20px;height:16px;padding:3px 0 5px"></button></section>',
  // 상자 바로 뒤에서 시작하는 요소의 여백은 공백이 있어도 다음 상자와 함께 넘어간다.
  '<section style="width:100px">XX <i style="width:68px;height:5px"></i><span style="padding:0 4px"> <i style="width:20px;height:5px"></i></span></section>',
  '<section style="width:100px">XX<i style="width:78px;height:5px"></i><span style="padding:0 4px"> <i style="width:20px;height:5px"></i></span></section>',
  '<section style="width:100px"><i style="width:120px;height:5px"></i> <span style="padding:0 4px"> <i style="width:20px;height:5px"></i></span></section>',
  '<section style="width:100px"><i style="width:95px;height:5px"></i> <span style="padding:0 4px"> <i style="width:20px;height:5px"></i></span></section>',
  '<section style="width:min-content"><i style="width:60px;height:5px"></i><span style="padding-left:6px"> XX</span></section>',
  // 끝나는 여백만 있는 요소도 앞줄의 끝에서 시작할 수 있다.
  ...[['ltr', 'padding-right:6px'], ['rtl', 'padding-left:6px']].flatMap(([direction, style]) => ['', 'padding:0 3px'].map(inner => '<section style="width:100px;direction:' + direction + '">XXXXXXXXXXXXX <span style="' + style + '"><span style="' + inner + '"> <i style="width:33px;height:5px"></i> X</span></span>X</section>')),
];

const tall = (align, style = '') => '<i style="width:10px;height:20px;vertical-align:' + align + ';' + style + '"></i>';
const raised = (align, content, tag = 'span') => '<' + tag + ' style="vertical-align:' + align + '">' + content + '</' + tag + '>';
/** 값과 줄 높이, 겹친 요소마다 자리를 정하는 규칙을 하나씩 담은 문단 */
const alignedParagraphs = [
  ...['', 'line-height:30px'].flatMap(style => ['baseline', 'middle', 'top', 'bottom', 'text-top', 'text-bottom', 'sub', 'super', '4px', '-4px', '50%', '-50%', 'calc(50% + 2px)'].map(align => [style, 'XX' + tall(align) + 'XX'])),
  // 줄보다 높은 상자가 여럿이면 가장 높은 것이 줄을 넓힌다. 높이가 같으면 앞에 있는 것이 넓힌다.
  ...[['top', 40, 'bottom', 50], ['top', 50, 'bottom', 40], ['top', 40, 'bottom', 40], ['bottom', 40, 'top', 40], ['top', 40, 'baseline', 20], ['bottom', 40, 'baseline', 20]].map(([a, x, b, y]) => ['', 'XX' + tall(a, 'height:' + x + 'px') + tall(b, 'height:' + y + 'px') + 'XX']),
  ...['super', 'sub', 'middle;font-size:20px', 'middle;line-height:30px', 'text-top;line-height:30px', 'text-bottom;font-size:20px', '50%;line-height:30px', 'top;line-height:30px'].map(align => ['', 'XX' + raised(align, 'X') + 'XX']),
  ...['top', 'bottom', 'middle', 'text-top', 'super'].map(align => ['', 'XX' + raised(align, 'X' + tall('baseline', 'height:30px')) + 'XX']),
  ['', 'XX' + raised('super', 'X' + raised('super', 'X')) + raised('top', 'X' + raised('sub', 'X' + tall('bottom')))],
  // 줄의 끝에 맞춘 것 안에 배경이 있는 요소가 있으면 그 요소의 줄 높이도 줄의 끝을 정하는 데 쓴다.
  ...['top', 'bottom'].flatMap(align => ['', 'vertical-align:4px', 'font-size:20px;line-height:10px'].map(style => ['line-height:7px', 'X' + raised(align, '<span style="' + style + '">X</span>') + 'X'])),
  // 접힌 공백만 남기고 다음 줄로 이어지는 요소는 배경이나 여백이 있어야 그 줄에서도 옮긴다.
  ...['sub', 'sup', 'span'].flatMap(tag => ['4px', '-4px', 'top;line-height:30px'].flatMap(align => ['width:100px', 'width:120px'].map(style => [style, 'XXXXXXXXXX' + raised(align, ' XX', tag)]))),
  ...['100px', '101px', '95px', '60px'].flatMap(width => ['<sub style=""> XXXXX</sub>', '<sub style=""> ' + tall('baseline', 'width:50px') + '</sub>', '<sub style=""> </sub>XXXXX'].map(rest => ['width:100px', '<i style="width:' + width + ';height:5px"></i>' + rest])),
].map(([style, content]) => '<section style="' + (style.includes('width') ? style : 'width:200px;' + style) + '">' + content + '</section>');

/** `vertical-align` 값. 절반은 기준선에 그대로 둔다. */
const verticalAlign = (next, pick) => next() < 0.5 && 'vertical-align:' + pick(['middle', 'middle', 'top', 'bottom', 'text-top', 'text-bottom', 'sub', 'super', '4px', '-7px', '50%', '-30%', 'calc(20% + 2px)']);

/** 글과 상자를 섞은 문단. 변이 반 픽셀에 놓이는 값은 피한다. `isAligned`이면 상자와 요소를 위아래로도 옮긴다. */
export function atomParagraphs({ count = 600, seed = 20280104, isAligned = false } = {}) {
  const next = generator(seed);
  const align = () => isAligned && verticalAlign(next, pick);
  const pick = values => values[Math.floor(next() * values.length)];
  const px = (low, high) => low + Math.floor(next() * (high - low + 1)) + 'px';
  const words = () => pick(['X', 'XX', 'XXX', 'XX X', 'XX XX', 'XXXX', 'X XX XXX', 'XX.', '(X', 'X, XX', 'XX\u00a0']);
  let isRtl = false;
  let isInButton = false;
  const space = () => pick(['', '', ' ', ' ', '  ']);
  const inline = (depth, inSpan, parent) => {
    const kind = next();
    if (kind < 0.36) return words();
    // 여백만 있는 인라인 요소와, 보존한 공백 뒤에서 줄을 바꾸는 이름 없는 Flex 항목은 이 검사에서 다루지 않는다.
    if (kind < 0.42) return inSpan || parent === 'b' || parent === 'u' ? words() : '<br>';
    if (kind < 0.54 && !inSpan) {
      const style = next() < 0.6 ? 'padding:' + pick(['0 4px', '3px', '0 0 0 6px', '2px 5px']) : next() < 0.4 ? 'font-size:20px;line-height:' + pick(['20px', '26px']) : '';
      const own = align();
      const isNested = isAligned && next() < 0.4;
      const tag = isAligned && next() < 0.2 ? pick(['sub', 'sup']) : 'span';
      return '<' + tag + ' style="' + [style, own].filter(Boolean).join(';') + '">' + (isNested ? words() + '<span style="' + (align() || '') + '">' + run(depth, 2, true, parent) + '</span>' : '') + run(depth, 3, true, parent) + '</' + tag + '>';
    }
    return atom(depth, parent);
  };
  const run = (depth, most, inSpan, parent) => Array.from({ length: 1 + Math.floor(next() * most) }, () => space() + inline(depth, inSpan, parent)).join('') + space();
  const edges = hasWidth => [
    // 너비가 음수인 상자는 다루지 않는다.
    next() < 0.3 && 'margin:' + pick(['0 4px', '3px', '5px 0 0 6px', '-4px 0 0', '0 0 -6px', hasWidth ? '0 -3px' : '0 3px', '10%']),
    next() < 0.2 && 'padding:' + pick(['3px', '2px 6px', '10%']),
    next() < 0.12 && 'border:2px solid #142a46',
  ];
  const atom = (depth, parent) => {
    // HTML은 `button` 안에 `button`을 넣을 수 없다.
    const tag = pick(['i', 'i', 'i', 'img', 'img', isInButton ? 'i' : 'button', 'b', 'u']);
    const sized = [next() < 0.45 && 'width:' + pick([px(6, 60), '50%', '100%', px(80, 140)]), next() < 0.4 && 'height:' + px(4, 34), next() < 0.08 && 'max-width:30px', next() < 0.08 && 'min-width:40px', next() < 0.1 && 'box-sizing:border-box'];
    const style = [...sized, ...edges(tag === 'img' || String(sized[0]).endsWith('px')), align()];
    if (tag === 'img') {
      if (next() < 0.25) style.push('max-width:100%');
      return '<img src="' + image + '" style="' + style.filter(Boolean).join(';') + '">';
    }
    if (next() < 0.12) style.push('overflow:hidden');
    if (next() < 0.12) style.push('line-height:' + pick(['16px', '7px']));
    if (tag === 'i' && next() < 0.15) style.push('text-align:' + pick(['center', 'right']));
    const outer = isInButton;
    isInButton ||= tag === 'button';
    let content = next() < 0.2 ? '' : depth < 2 ? run(depth + 1, 3, false, tag) : words();
    isInButton = outer;
    if (tag === 'i' && next() < 0.12) content = '<p style="margin:' + px(0, 5) + ' 0">' + words() + '</p>' + content;
    if ((tag === 'b' || tag === 'u') && next() < 0.4) { content = '<p style="margin:0">' + words() + '</p><p style="margin:3px">' + words() + '</p>'; style.push(next() < 0.5 && 'align-items:' + pick(isRtl ? ['center', 'flex-end'] : ['center', 'flex-end', 'baseline'])); }
    return '<' + tag + ' style="' + style.filter(Boolean).join(';') + '">' + content + '</' + tag + '>';
  };
  const paragraph = () => {
    // 오른쪽에서 왼쪽으로 쓰는 Flex의 기준선 정렬은 아직 받지 않는다.
    isRtl = next() < 0.12;
    const style = [
      'width:' + pick(['60px', '90px', '120px', '140px', '183px', 'max-content', 'min-content', 'fit-content']),
      next() < 0.3 && 'text-align:' + pick(['center', 'right', 'end', 'justify', 'justify']), next() < 0.12 && 'text-indent:' + pick(['12px', '10%', '-8px']), next() < 0.12 && 'white-space:' + pick(['nowrap', 'pre-wrap', 'pre-line']),
      next() < 0.2 && 'line-height:' + pick(['16px', '25px', '6px']), next() < 0.1 && 'letter-spacing:' + pick(['2px', '-1px']), next() < 0.08 && 'word-spacing:4px', isRtl && 'direction:rtl', next() < 0.15 && 'padding:4px 6px', next() < 0.06 && 'overflow-wrap:anywhere', next() < 0.05 && 'word-break:break-all',
    ];
    return '<section style="' + style.filter(Boolean).join(';') + '">' + run(0, 7, false) + '</section>';
  };
  const paragraphs = Array.from({ length: count }, paragraph);
  // 문단보다 넓은 상자 뒤의 보존한 공백은 아직 Chrome과 다르다.
  return isAligned ? [...paragraphs.filter(html => !/pre-wrap/.test(html)), ...alignedParagraphs] : [...paragraphs, ...rareParagraphs];
}

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율과, 그 배율에서 비교하는 문서의 수 */
export const scale = 2.625;
const scaledCount = 80;
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 반투명한 묶음과 이미지, 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/opacity|<img|underline|overline|<section[^>]*line-through/.test(html)).slice(0, scaledCount);
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. `span`은 언제나 `section` 안에 있다. */
const colors = { section: '#ffe9a8', kbd: '#90dbc7', var: '#f4b183', code: '#a9d18e', nav: '#244878', p: '#d5dde5' };
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0;color:#142a46}body,section,span,kbd,var,code,button{font:10px/10px Ahem}section,p{margin:0}button{border:0;padding:0;border-radius:0;color:#142a46;background-color:#b4a7d6}'
  + Object.entries(colors).map(([tag, color]) => tag + '{background-color:' + color + '}').join('');

/** 줄 안의 자리에 소수가 생기는 밑줄. 글자와 상자 사이의 공백에서 선이 놓인 행을 읽는다. */
export const underlineCards = Array.from({ length: 12 }, (_, i) => '<section style="width:120px;margin:20px 4px;text-decoration:underline">X <kbd style="display:inline-block;width:10px;height:' + (9 + i) + 'px"></kbd></section>');
/** 밑줄이 있는 행을 읽는 열의 자리(CSS px) */
export const underlineColumn = 19;

/** 줄에서 위아래로도 옮긴 문단과 카드 */
export const alignCardStyle = cardStyle + smallText;
export const aligned = {
  paragraphs: () => atomParagraphs({ count: 420, seed: 20281224, isAligned: true }),
  cards: () => atomCards({ count: 240, seed: 20281225, isAligned: true }),
};

/** 겹친 글과 상자. 그리는 순서와 입력을 받는 요소를 비교한다. */
export function atomCards({ count = 260, seed = 20280117, isAligned = false } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const align = () => isAligned && verticalAlign(next, pick);
  const words = () => pick(['X', 'XX', 'XXX', 'XX X', 'X XX']);
  const space = () => pick(['', '', ' ']);
  const atom = (depth, isItem = false) => {
    // 검사용 칠하기는 이미지를 늘이지 않는다. Flex와 Grid의 항목은 늘어날 수 있다.
    const tag = pick(['kbd', 'var', 'code', 'kbd', 'var', isItem ? 'var' : 'img', 'button']);
    const isPositioned = next() < 0.3;
    const style = [
      tag !== 'img' && next() < 0.55 && 'width:' + (10 + Math.floor(next() * 50)) + 'px', tag !== 'img' && next() < 0.55 && 'height:' + (6 + Math.floor(next() * 36)) + 'px',
      next() < 0.6 && 'margin:' + pick(['0 0 0 -12px', '0 -9px 0 0', '-14px 0 0', '0 0 -11px', '3px 5px', '-6px -7px']),
      isPositioned && 'position:relative;top:' + pick(['-7px', '6px', '13px']) + ';left:' + pick(['-11px', '8px', '0']), isPositioned && next() < 0.5 && 'z-index:' + pick(['-1', '0', '1']),
      align(), next() < 0.12 && 'opacity:.5', tag !== 'img' && next() < 0.12 && 'border:3px solid #c9507a', next() < 0.1 && !isAligned && 'border-radius:8px',
    ];
    if (tag === 'img') return '<img src="' + image + '" style="' + style.filter(Boolean).join(';') + '">';
    const isHidden = next() < 0.15 && !style.some(item => String(item).startsWith('border:'));
    const display = pick(['inline-block', 'inline-block', 'inline-flex', 'inline-grid']);
    style.unshift(tag !== 'button' && 'display:' + display);
    style.push(next() < 0.25 && 'padding:' + pick(['3px', '2px 6px']), isHidden && 'overflow:hidden', next() < 0.05 && 'visibility:hidden');
    const absolute = next() < 0.12 ? '<nav style="position:absolute;width:16px;height:16px;' + pick(['', 'z-index:1;']) + pick(['', 'margin:-6px 0 0 -8px', 'top:20px;left:30px']) + '"></nav>' : '';
    const block = next() < 0.15 ? '<p style="margin-top:' + pick(['0', '-4px']) + '">' + words() + '</p>' : '';
    return '<' + tag + ' style="' + style.filter(Boolean).join(';') + '">' + (next() < 0.7 ? words() : '') + absolute + block + (depth < 2 && next() < 0.35 && tag !== 'button' ? space() + atom(depth + 1, display !== 'inline-block') + words() : '') + '</' + tag + '>';
  };
  const inline = () => {
    const kind = next();
    if (kind < 0.35) return words();
    if (isAligned && kind < 0.42) return raised((align() || 'vertical-align:super').slice(15), words() + space() + raised('sub', words()), pick(['span', 'sub', 'sup']));
    if (kind < 0.48) return '<span style="' + (isAligned ? (align() || '') + ';' : '') + pick(['background-color:#e6b8af', 'text-decoration:underline', 'padding:2px 4px;background-color:#e6b8af', 'border:2px solid #142a46', 'color:#c9507a;text-decoration:line-through']) + '">' + words() + space() + atom(1) + space() + words() + '</span>';
    return atom(0);
  };
  const card = () => {
    const style = ['width:' + pick(['100px', '130px', '150px']), 'margin:' + pick(['20px 4px', '14px 10px']), next() < 0.3 && 'line-height:' + pick(['16px', '24px']), next() < 0.2 && 'text-align:' + pick(['center', 'right', 'justify']), next() < 0.15 && 'overflow:hidden', next() < 0.12 && 'position:relative', next() < 0.1 && 'text-decoration:underline', next() < 0.1 && 'white-space:nowrap', next() < 0.1 && 'direction:rtl', isAligned && next() < 0.2 && 'text-decoration:' + pick(['underline', 'overline', 'line-through'])];
    const block = next() < 0.25 ? '<p style="height:14px;margin:' + pick(['0', '-6px 0 -5px 20px']) + '"></p>' : '';
    const run = () => Array.from({ length: 2 + Math.floor(next() * 4) }, () => inline() + space()).join('');
    return '<ul><section style="' + style.filter(Boolean).join(';') + '">' + run() + block + (block ? words() + run() : '') + '</section></ul>';
  };
  return Array.from({ length: count }, card);
}
