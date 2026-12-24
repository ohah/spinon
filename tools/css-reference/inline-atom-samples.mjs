import { generator } from './flex-tree-samples.mjs';

/** 가로 16, 세로 10인 PNG */
export const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';
/** 두 화면에서 함께 쓰는 스타일. `i`, `b`, `u`는 글 사이에 놓는 상자이고 `span`은 상자를 감싸는 인라인 요소이다. */
export const styleSheet = 'body{margin:0;color:#142a46}body,section,span,i,b,u,button{font:10px/10px Ahem;text-decoration:none}section{margin:0 0 7px;background-color:#ffe9a8}'
  + 'i{display:inline-block;background-color:#90dbc7}b{display:inline-flex;background-color:#f4b183}u{display:inline-grid;background-color:#a9d18e}span{background-color:#d5dde5}button{border:0;padding:0;border-radius:0;color:#142a46;background-color:#b4a7d6}';

/** 드물게 만나는 규칙을 하나씩 담은 문단 */
const rareParagraphs = [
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
];

/** 글과 상자를 섞은 문단. 변이 반 픽셀에 놓이는 값은 피한다. */
export function atomParagraphs({ count = 600, seed = 20280104 } = {}) {
  const next = generator(seed);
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
      return '<span style="' + style + '">' + run(depth, 3, true, parent) + '</span>';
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
    const style = [...sized, ...edges(tag === 'img' || String(sized[0]).endsWith('px'))];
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
  // 뒤에 오는 글이 달라지면 Chrome이 앞에 있는 상자의 너비도 다르게 정하는 문단은 뺀다.
  const isUnstable = html => html.includes('XXXX</i> </i>XX </i> </span> <button style="margin:-4px 0 0"><i style="width:45px');
  return [...Array.from({ length: count + 1 }, paragraph).filter(html => !isUnstable(html)), ...rareParagraphs];
}

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율과, 그 배율에서 비교하는 문서의 수 */
export const scale = 2.625;
const scaledCount = 80;
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 반투명한 묶음과 이미지, 픽셀에 걸친 밑줄의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/opacity|<img|underline/.test(html)).slice(0, scaledCount);
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. `span`은 언제나 `section` 안에 있다. */
const colors = { section: '#ffe9a8', kbd: '#90dbc7', var: '#f4b183', code: '#a9d18e', nav: '#244878', p: '#d5dde5' };
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0;color:#142a46}body,section,span,kbd,var,code,button{font:10px/10px Ahem}section,p{margin:0}button{border:0;padding:0;border-radius:0;color:#142a46;background-color:#b4a7d6}'
  + Object.entries(colors).map(([tag, color]) => tag + '{background-color:' + color + '}').join('');

/** 줄 안의 자리에 소수가 생기는 밑줄. 글자와 상자 사이의 공백에서 선이 놓인 행을 읽는다. */
export const underlineCards = Array.from({ length: 12 }, (_, i) => '<section style="width:120px;margin:20px 4px;text-decoration:underline">X <kbd style="display:inline-block;width:10px;height:' + (9 + i) + 'px"></kbd></section>');
/** 밑줄이 있는 행을 읽는 열의 자리(CSS px) */
export const underlineColumn = 19;

/** 겹친 글과 상자. 그리는 순서와 입력을 받는 요소를 비교한다. */
export function atomCards({ count = 260, seed = 20280117 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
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
      next() < 0.12 && 'opacity:.5', tag !== 'img' && next() < 0.12 && 'border:3px solid #c9507a', next() < 0.1 && 'border-radius:8px',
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
    if (kind < 0.48) return '<span style="' + pick(['background-color:#e6b8af', 'text-decoration:underline', 'padding:2px 4px;background-color:#e6b8af', 'border:2px solid #142a46', 'color:#c9507a;text-decoration:line-through']) + '">' + words() + space() + atom(1) + space() + words() + '</span>';
    return atom(0);
  };
  const card = () => {
    const style = ['width:' + pick(['100px', '130px', '150px']), 'margin:' + pick(['20px 4px', '14px 10px']), next() < 0.3 && 'line-height:' + pick(['16px', '24px']), next() < 0.2 && 'text-align:' + pick(['center', 'right', 'justify']), next() < 0.15 && 'overflow:hidden', next() < 0.12 && 'position:relative', next() < 0.1 && 'text-decoration:underline', next() < 0.1 && 'white-space:nowrap', next() < 0.1 && 'direction:rtl'];
    const block = next() < 0.25 ? '<p style="height:14px;margin:' + pick(['0', '-6px 0 -5px 20px']) + '"></p>' : '';
    const run = () => Array.from({ length: 2 + Math.floor(next() * 4) }, () => inline() + space()).join('');
    return '<ul><section style="' + style.filter(Boolean).join(';') + '">' + run() + block + (block ? words() + run() : '') + '</section></ul>';
  };
  return Array.from({ length: count }, card);
}
