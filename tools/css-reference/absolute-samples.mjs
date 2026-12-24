import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율과, 그 배율에서 비교하는 문서의 수 */
export const scale = 2.625;
export const scaledCount = 90;
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. 요소마다 색이 다르다. */
const blocks = { section: '#ffe9a8', article: '#90dbc7', header: '#d5dde5', footer: '#c9507a', nav: '#244878', div: '#f4b183', menu: '#a9d18e' };
/** 원래 인라인인 요소. 절대 위치를 쓰면 상자가 된다. */
const inlines = { kbd: '#b4a7d6', var: '#ffad52', code: '#7f9bb3' };
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0;color:#142a46}body,kbd,var,code{font:10px/10px Ahem}ul,menu{margin:0;padding:0;list-style:none}ul{position:relative;z-index:0;overflow:hidden;width:160px;height:120px}'
  + Object.entries({ ...blocks, ...inlines }).map(([tag, color]) => tag + '{background-color:' + color + '}').join('');

/** 절대 위치 상자를 블록과 Flex, Grid, 글 사이에 놓는다. 변이 반 픽셀에 놓이는 값은 피한다. */
export function absoluteCards({ count = 300, seed = 20271227 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const px = (low, high) => low + Math.floor(next() * (high - low + 1)) + 'px';
  const words = () => pick(['X', 'XX', 'XX X', 'XXX XX', 'X XX XXX', 'XX XX XX XX']);
  const inset = () => pick([px(-16, 40), px(-16, 40), px(0, 20), '0', '10%', '50%', 'calc(25% + 3px)']);
  const card = () => {
    const names = Object.keys(blocks).sort(() => next() - 0.5);
    const inlineNames = Object.keys(inlines).sort(() => next() - 0.5);
    const box = (depth, parent, isRtl) => {
      const isAbsolute = next() < 0.45;
      const isInline = isAbsolute && !isRtl && inlineNames.length && next() < 0.4;
      const tag = isInline ? inlineNames.pop() : names.pop();
      if (!tag) return '';
      const isPositioned = isAbsolute || next() < 0.3;
      const isItem = parent !== 'block';
      const style = [isPositioned && 'position:' + (isAbsolute ? 'absolute' : 'relative')];
      if (isAbsolute) {
        const sides = ['top', 'right', 'bottom', 'left'].filter(() => next() < 0.42);
        // 오른쪽에서 왼쪽으로 쓰는 라틴 글 사이의 자리는 Chrome도 줄바꿈에 따라 다르게 정한다.
        if (isRtl && !sides.includes('top') && !sides.includes('bottom')) sides.push('top');
        for (const side of sides) style.push(side + ':' + inset());
        style.push(next() < 0.5 && 'width:' + pick([px(18, 70), '40%', 'min-content', 'max-content']), next() < 0.45 && 'height:' + pick([px(8, 40), '30%']));
        style.push(next() < 0.25 && 'margin:' + pick(['auto', '4px', '-5px 0 0 6px', '0 auto', 'auto 0 0 5px', '10%']), next() < 0.1 && 'max-width:50px', next() < 0.1 && 'min-height:24px', next() < 0.15 && 'box-sizing:border-box');
      } else {
        style.push(next() < 0.6 && 'width:' + pick([px(24, 90), '71%']), next() < 0.55 && 'height:' + px(12, 50), next() < 0.3 && 'margin:' + px(0, 8) + ' ' + px(0, 6), isPositioned && next() < 0.4 && 'top:' + px(-8, 12));
      }
      const display = depth < 2 && next() < 0.35 ? pick(['flex', 'flex', 'grid']) : 'block';
      if (display !== 'block') {
        style.push('display:' + display, next() < 0.6 && 'align-items:' + pick(['center', 'flex-end', 'flex-start']), next() < 0.6 && 'justify-content:' + pick(['center', 'flex-end', 'space-between']));
        style.push(display === 'flex' && next() < 0.3 && 'flex-direction:' + pick(isRtl ? ['column'] : ['column', 'row-reverse']));
      }
      // Chrome은 자르는 상자의 테두리 위에서 잘려 나간 자식에게 입력을 준다. 이 동작은 따르지 않는다.
      const isHidden = next() < 0.2;
      style.push(
        isPositioned && next() < 0.35 && 'z-index:' + pick(['-1', '0', '1', '2']), isHidden && 'overflow:hidden',
        next() < 0.2 && 'padding:' + pick(['4px', '2px 7px', '6%']), !isHidden && next() < 0.15 && 'border:' + pick(['2px', '3px']) + ' solid #142a46', next() < 0.08 && 'border-radius:9px',
        isItem && 'flex:none', isItem && next() < 0.2 && 'align-self:' + pick(['center', 'flex-end', 'stretch']), isItem && next() < 0.12 && 'order:' + pick(['-1', '1']),
      );
      const turned = display === 'block' && !isInline && next() < 0.1;
      if (turned) style.push('direction:rtl');
      if (display === 'block' && next() < 0.15) style.push('text-align:' + pick(['center', 'right']));
      if (display === 'block' && next() < 0.06) style.push('text-indent:8px');
      const rtl = isRtl || turned;
      const children = depth < 3 ? Array.from({ length: Math.floor(next() * 3.4) }, () => (next() < 0.35 ? words() + pick(['', ' ']) : '') + box(depth + 1, display, rtl)).join('') : '';
      return '<' + tag + ' style="' + style.filter(Boolean).join(';') + '">' + children + (next() < 0.5 ? words() : '') + '</' + tag + '>';
    };
    return '<ul>' + box(0, 'block', false) + (next() < 0.2 ? words() : '') + box(0, 'block', false) + '</ul>';
  };
  return Array.from({ length: count }, card);
}

/** 이미지와 목록, 버튼처럼 만드는 방법이 다른 요소 */
export function elementCards(image) {
  const at = 'position:absolute;';
  const img = style => '<img src="' + image + '" style="' + at + style + '">';
  return [
    img(''), img('right:6px;bottom:4px'), img('inset:0;margin:auto'), 'XX' + img('') + 'XX', '<section style="overflow:hidden;height:30px">XX' + img('') + '</section>',
    '<section style="position:relative;width:70px;height:60px;overflow:hidden;border-radius:12px">' + img('top:-10px;left:-10px') + '</section>',
    '<menu style="padding-left:30px;list-style:disc"><li>XX</li><li style="' + at + 'right:10px;background:#ffe9a8">X XX</li><li>X</li></menu>',
    '<div style="display:flex"><button style="position:relative;font:10px/10px Ahem;color:#142a46;background:#ffe9a8;border:0;padding:6px 12px;border-radius:0">XX X<var style="' + at + 'top:-3px;right:-6px;padding:1px 3px;border-radius:9px">X</var></button></div>',
    '<section style="position:relative;height:50px;margin:10px"><nav style="' + at + 'top:100%;left:0;margin-top:4px;padding:3px">XX X</nav></section>',
    '<section style="' + at + 'inset:10px;padding:6px"><article style="height:50%"><nav style="height:50%"></nav></article></section>',
    '<section style="' + at + 'top:20px;height:40px;padding:6px"><article style="height:50%;width:50%">XXXX</article></section>',
    '<hr style="' + at + 'top:30px;left:10px;right:10px;margin:0;border:0;height:3px;background:#c9507a">',
    '<section style="display:none">X<nav style="' + at + 'top:0;left:0;width:20px;height:20px"></nav></section>XX',
    '<section style="visibility:hidden;' + at + 'inset:10px">X<nav style="visibility:visible;' + at + 'top:9px;left:20px;width:20px;height:20px"></nav></section>',
    '<section style="' + at + 'inset:10px 20px;box-shadow:0 0 0 4px #244878;display:grid;grid-template-columns:1fr 1fr;gap:4px"><nav style="' + at + 'grid-column:2;inset:0"></nav><article>X</article></section>',
    // 기준 상자보다 큰 상자의 `auto` 여백은 음수가 된다. 높이를 내용으로 정한 Flex는 백분율의 기준이 아니다.
    '<section style="display:flex;position:relative;width:60px;height:16px;margin:30px 0 0 10px"><nav style="' + at + 'inset:0 0 0 5px;width:20px;height:27px;margin:auto 0 0"></nav></section>',
    '<section style="display:flex;align-items:flex-start"><article style="display:flex;align-items:flex-start;width:90px"><nav style="position:relative;top:50%;width:20px;height:20px"></nav><header style="position:relative;bottom:-25%;width:20px;height:40px"></header></article></section>',
    '<section style="width:60px;white-space:nowrap;overflow:hidden">XXXX<nav style="' + at + 'left:50px;top:4px;width:30px;height:20px"></nav></section>',
  ].map(html => '<ul>' + html + '</ul>');
}

/** 방향을 바꾸는 제어 문자로 감싸 Ahem의 글자를 오른쪽에서 왼쪽으로 흐르게 한다. */
const turn = text => '&#x202e;' + text + '&#x202c;';
const anchor = tag => '<' + tag + ' class="at"></' + tag + '>';
/** 위치를 정하지 않은 상자를 글 사이에 놓는다. `span`은 원래 인라인, `p`는 원래 블록이다. */
export const anchorStyle = 'body{margin:0}body,span{font:10px/10px Ahem}span,p{margin:0}article{position:relative;width:100px;margin:0}.at{position:absolute;width:7px;height:7px}h4{height:12px;margin:0 0 5px}';
const between = [
  '@XX XX', 'XX@', 'XX@XX', 'XX @ XX', 'XX@ XX', 'XXXX XXXX @XXXX XX', 'XXXX XXXX@ XXXX XX', 'XXXX XXXX XXXX@ XX', 'XX<br>@XX', 'XX@<br>XX', 'XX @', '@',
  '<h4></h4>@', '<h4></h4>XX@<h4></h4>', '<h4></h4>@<h4></h4>', 'XX<span style="padding:0 5px">X@X</span>', 'XX<span style="padding:0 5px">@X</span>X', 'X<span style="padding:0 5px">XX</span>@X', 'XX<span>X</span>@', 'XXX@', 'XXX @', 'X XXX@ X',
  'XX@<span style="font-size:20px;line-height:30px">X</span>', 'XXXXXXXXXXXX @X', turn('XXX XX ') + '@' + turn('X'), turn('XXX XX') + '@', 'XX @' + turn('XXX'), turn('XXX') + ' @XX',
];
const lines = ['', 'width:95px', 'width:26px', 'text-align:center', 'text-align:right', 'text-align:end;padding:3px 6px', 'text-indent:20px', 'text-indent:10%;text-align:right', 'line-height:30px', 'white-space:nowrap', 'display:flex', 'display:flex;justify-content:center;align-items:flex-end;height:30px', 'display:flex;flex-direction:column', 'display:grid'];
export const anchorCases = lines.flatMap(line => between.flatMap(content => ['span', 'p'].map(tag => '<article style="' + line + '">' + content.replace('@', anchor(tag)) + '</article>')));
/** 오른쪽에서 왼쪽으로 쓰는 문단. 라틴 글 사이의 자리는 줄바꿈에 따라 달라서 넣지 않는다. */
const turned = ['@' + turn('XXX XX'), turn('XXX XX ') + '@' + turn('XX'), turn('XXX XX') + '@' + turn('X'), turn('XXX XX') + '@', turn('XX') + '<br>@' + turn('X'), '<h4></h4>@', '@'];
export const turnedCases = ['', 'width:70px', 'text-align:center', 'text-align:left', 'text-indent:20px', 'padding:3px 6px'].flatMap(line => turned.flatMap(content => ['span', 'p'].map(tag => '<article style="direction:rtl;' + line + '">' + content.replace('@', anchor(tag)) + '</article>')));

/** 한 문서에 함께 놓는 문단의 수 */
export const anchorsPerPage = 56;

/** 화면을 기준으로 놓는 상자. 문서마다 따로 연다. */
export const fixedCases = [
  'top:10px;left:20px', 'bottom:12px;right:8px', 'inset:20px 30px', 'top:0;left:0;right:0;height:40px', 'left:50%;bottom:10%;width:80px;height:30px', 'top:30px;width:50%', 'right:0;height:25%', 'inset:0;margin:auto;width:90px;height:50px', '', 'top:auto;left:12px;margin:5px',
].flatMap(style => ['', 'position:relative;top:15px;left:10px', 'position:absolute;top:60px;left:40px;width:120px;overflow:hidden', 'display:flex;justify-content:flex-end', 'overflow:hidden;height:20px'].map(parent => '<section style="' + parent + '">XX<footer style="position:fixed;' + style + '">XXX XX</footer></section>'))
  // 화면에 고정한 요소는 `z-index`가 없어도 자손의 층을 가둔다.
  .concat(['', 'z-index:0', 'z-index:2'].flatMap(style => ['5', '-1', 'auto'].map(inner => '<section style="position:fixed;top:0;left:0;width:60px;height:60px;' + style + '">X<nav style="position:absolute;z-index:' + inner + ';inset:10px -30px -30px 10px"></nav></section><article style="position:relative;z-index:1;width:70px;height:70px"></article>')));
/** `html`과 `body`에 쓰는 선언. `p`는 그 안의 문단이다. */
export const rootCases = [
  ['', 'position:absolute'], ['', 'position:absolute;top:20px;left:30px;width:100px'], ['', 'position:absolute;inset:10px 20px;margin:0'], ['', 'position:fixed;right:0;bottom:5px'], ['', 'position:relative;top:10%;left:6px;z-index:-1'],
  ['position:relative;top:10px;left:6px', ''], ['position:relative;top:10%;width:200px', 'position:absolute;right:0'], ['height:100%', 'height:50%;position:relative'],
];
export const fixedStyle = 'body{margin:8px;font:10px/10px Ahem}section{background-color:#ffe9a8}article{background-color:#90dbc7}nav{background-color:#244878}footer{background-color:#c9507a}';
/** 상자의 가장자리에 걸친 점. 둥근 모서리에 맞닿은 점과, 소수 자리에서 끝나는 글자를 고른다. */
export const pointCases = [
  ['left:5px;top:25px;width:10px;height:36px;border-radius:9px', '', [[14, 26], [14, 25], [13, 25], [5, 26], [5, 25], [14, 59], [14, 60]]],
  ['left:4px;top:12.2px;height:3px', 'XX', [[6, 11], [6, 12], [6, 21], [6, 22], [6, 23]]],
  ['left:4px;top:12.6px;height:3px', 'XX', [[6, 11], [6, 12], [6, 21], [6, 22], [6, 23]]],
  ['left:10.3px;top:4px;width:5px', 'XX', [[9, 8], [10, 8], [29, 8], [30, 8], [31, 8]]],
].map(([style, text, points]) => ({ html: '<section style="position:fixed;' + style + '">' + text + '</section>', points }));

/** 화면을 기준으로 놓은 문서에서 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const fixedStep = 10;
export const screen = [360, 300];
