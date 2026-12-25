import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
/** 덧붙인 글은 색을 따로 정하지 않으면 요소의 색을 따른다. 이름의 첫 글자로 입력을 받는 요소를 구별한다. */
export const cardStyle = 'ul{position:relative;z-index:0;overflow:hidden;margin:0;padding:0;list-style:none;width:160px;height:120px}body{margin:0}body,section,em,b,kbd,p,li,button,h4{font:10px/16px Ahem}'
  + 'section{margin:8px 12px;color:#c9507a;background-color:#ffe9a8}b{color:#142a46}em{background-color:#f4b183}kbd{display:inline-block;color:#2f855a;background-color:#90dbc7}p{margin:0;background-color:#d5dde5}button{border:0;padding:3px;color:#142a46;background-color:#d5dde5}';
/** 배율이 있는 화면을 흉내 내는 검사용 칠하기는 픽셀에 걸친 선의 끝을 다루지 않는다. */
export const scaledCards = cards => cards.filter(html => !/underline|line-through/.test(html)).slice(0, 80);

/** 스타일시트는 문서 전체에 적용되므로 카드마다 다른 클래스를 쓴다. `&`를 그 클래스로 바꾼다. */
const numbered = cards => cards.map(([rules, content], i) => '<ul><style>' + rules.replaceAll('&', '.c' + i) + '</style>' + content.replaceAll('&', 'c' + i) + '</ul>');
const section = (style, content, more = '') => '<section class="&" style="' + style + '"' + more + '>' + content + '</section>';
const both = '&::before{content:"XX"}&::after{content:"X"}';
/** 규칙을 하나씩 담은 카드 */
const rareCards = [
  // 상자를 만드는 값과 만들지 않는 값
  ...['"X"', "'X' 'XX'", '""', '" "', 'none', 'normal', 'attr(data-t)', 'attr(data-none)', '"X" attr(data-t)', '"X" / "XX"', '"\\58\\58"', 'var(--c)', 'initial', '"X" "\\a" "XX"'].flatMap(value => ['', 'padding:0 5px;background-color:#90dbc7'].map(style => ['&::before{content:' + value + ';' + style + '}', section('width:90px;--c:"XXX"', 'XX', ' data-t="XXX X"')])),
  ['&{content:"X"}', section('width:90px', 'XX')],
  // 옛 문법과 우선순위, 상태
  ['&:before{content:"X"}&:after{content:"XX"}', section('width:90px', 'XX')], ['&::before{content:"X"}section&::before{content:"XXX"}&::before{content:"XX"}', section('width:90px', 'XX')], ['&::before{content:"X"!important}&::before{content:none}', section('width:90px', 'XX')], ['& b::after{content:"XX";color:#c9507a}& b:last-child::after{content:none}', section('width:120px', '<b>X</b> <b>X</b> <b>X</b>')],
  ['&,&::before,&::after{box-sizing:border-box}&::before{content:"";display:block;width:40px;height:20px;padding:5px;background-color:#244878}', section('width:90px', 'XX')],
  // 줄바꿈으로 끝난 글의 뒤에 있던 상자는 들여 쓰지 않는다.
  ...['', 'direction:rtl', 'text-align:center'].map(style => ['&::after{content:"";position:absolute;width:9px;height:9px;background-color:#142a46}', section('width:90px;text-indent:14px;' + style, 'XX<br>')]),
  // 요소의 글과 이어진다. 공백과 줄바꿈도 요소로 감싼 글과 같다.
  ...['XX', ' XX ', 'XX XXXX XXX XX', '', ' ', 'XX<br>', '<br>XX', '<b>XX</b>', '<p>XX</p>', 'XX<p>XX</p>', '<p>XX</p>XX', '<kbd style="width:20px;height:9px"></kbd>'].flatMap(content => ['', 'text-align:center', 'direction:rtl', 'white-space:pre-wrap'].map(style => [both, section('width:70px;' + style, content)])),
  // 스타일은 요소에서 이어지고, 상자의 크기와 여백은 스스로 정한다.
  ...['display:block', 'display:block;width:30px;height:7px', 'display:block;margin:5px 0', 'display:inline-block;width:20px;height:9px', 'display:inline-block;padding:3px;margin:0 4px', 'display:flex;gap:4px', 'display:none', 'position:absolute;left:0;top:0;width:12px;height:12px', 'position:absolute;width:12px;height:12px', 'position:absolute;inset:0;z-index:-1', 'display:block;position:relative;left:9px;top:4px', 'vertical-align:4px', 'font-size:20px', 'display:block;opacity:.5', 'display:inline-block;opacity:.5', 'visibility:hidden', 'text-decoration:line-through', 'border:2px solid #142a46', 'border-radius:8px;padding:0 6px', 'display:inline-block;box-shadow:3px 3px 0 #142a46', 'outline:2px solid #142a46', 'background-image:linear-gradient(90deg,#fff,#244878)', 'overflow:hidden;display:block;width:15px', 'text-overflow:ellipsis;overflow:hidden;white-space:nowrap;display:block;width:35px', 'line-height:30px', 'letter-spacing:3px', 'text-transform:lowercase', 'float:none;clear:none']
    .flatMap(style => ['&::before', '&::after'].map(name => [name + '{content:"XX XX";color:#2f855a;background-color:#a9d18e;' + style + '}', section('width:100px;position:relative', 'XXX XX')])),
  // Flex와 Grid의 항목이 된다.
  ...['display:flex', 'display:flex;justify-content:space-between', 'display:flex;flex-direction:column', 'display:flex;align-items:center;height:40px', 'display:grid;grid-template-columns:30px 40px', 'display:grid;grid-template-columns:auto 1fr;gap:4px', 'display:inline-flex'].flatMap(style => ['&::before{content:"XX"}&::after{content:"X"}', '&::before{content:"";width:9px;height:9px;background-color:#244878}&::after{content:"X";margin-left:auto;background-color:#90dbc7}', '&::before{content:"X";order:1}'].map(rules => [rules, section('width:120px;' + style, 'XX<p>XX</p>')])),
  // 글이 비었거나 공백뿐이어도 익명 항목이 생겨서 상자의 기준선을 정한다.
  ...['""', '" "', '"\\a"'].flatMap(value => ['inline-flex', 'inline-grid'].flatMap(display => ['normal', 'pre'].flatMap(space => ['padding:3px;height:8px', 'border:4px solid #142a46;width:9px', 'align-items:flex-start;height:20px', 'align-items:center;height:14px;width:14px']
    .map(style => ['&::before{content:' + value + ';display:' + display + ';white-space:' + space + ';background-color:#90dbc7;' + style + '}', section('width:90px', 'XX')])))),
  ...['flex', 'grid'].flatMap(display => ['""', '" "'].map(value => ['&::after{content:' + value + ';display:' + display + ';width:6px}', '<section style="width:90px">XX <kbd class="&">XX X</kbd></section>'])),
  // 다른 요소에 붙인다.
  [both, section('width:120px', '').replace('&', '') + '<section style="width:120px">XX <b class="&">XX</b> XX</section>'], ['&::before{content:"XX";background-color:#90dbc7}', '<section style="width:60px">XX <b class="&">XX XXX</b> XX</section>'], [both, '<section>X <kbd class="&" style="width:40px">XX</kbd></section>'], [both, '<section>X <kbd class="&"></kbd> X</section>'], [both, '<button class="&" style="width:90px;height:40px">XX</button>'], [both, '<h4 class="&" style="margin:9px">XX</h4>'],
  ...['disc', 'square'].flatMap(type => ['', 'display:block'].map(style => ['&::before{content:"XX";' + style + '}', '<div style="padding:0 0 0 30px"><li class="&" style="list-style:' + type + '">XX</li></div>'])),
  ['&::before,&::after{content:"XX"}', '<section>XX<br class="&">XX</section>'], ['& *::before{content:"X"}', '<section class="&"><b>X</b><p>X<b></b></p></section>'],
  // 위아래 여백을 합치지 않게 하거나 줄을 나눌 때 쓰는 빈 상자
  ...['display:block', 'display:flow-root', 'display:block;height:1px', 'display:table', 'display:table;clear:both'].map(style => ['&::before,&::after{content:"";' + style + '}', '<section class="&"><p style="margin:9px 0">XX</p></section><section>XX</section>']),
  ...['""', '" "'].flatMap(value => ['', 'display:flex;gap:9px;', 'text-align:center;'].map(style => ['&::before,&::after{content:' + value + ';display:table}&::after{clear:both}', section(style + 'width:90px', 'XX<p style="margin:9px 0">XX</p>')])),
  ['&::after{content:"";position:absolute;inset:-4px;border:2px solid #142a46}', section('width:60px;position:relative;margin:20px', 'XX')], ['&::before{content:"";display:block;padding-top:50%}', section('width:80px', 'XX')], ['&::before{content:"";flex:1;height:2px;background-color:#142a46;margin-right:5px}&::after{content:"";flex:1;height:2px;background-color:#142a46;margin-left:5px}', section('width:130px;display:flex;align-items:center', 'XX')],
  ['&::before{content:"XX";display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:1}', section('width:60px', 'XX')], ['&::before{content:"X";position:absolute;left:0}', section('width:80px;padding-left:20px;position:relative;box-sizing:border-box', 'XX XX XX')],
];

/** 앞뒤에 상자를 덧붙인 카드. 덧붙인 상자의 모양과 요소의 종류, 내용을 섞는다. */
export function generatedCards({ count = 220, seed = 20290501 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, text) => next() < chance ? text : '';
  // 줄 안에 놓이는 상자는 아직 자리를 옮기거나 반투명하게 만들 수 없고, 인라인 요소에는 블록을 넣을 수 없다.
  const rule = isInline => {
    const kind = next() * (isInline ? 0.62 : 1);
    const sized = kind >= 0.45;
    const decoration = [
      maybe(0.45, 'background-color:' + pick(['#90dbc7', '#a9d18e', '#f4b183'])), maybe(0.3, 'color:' + pick(['#142a46', '#2f855a'])), maybe(0.3, 'padding:' + pick(['0 4px', '2px 7px', '0 0 0 12px', '3px'])),
      maybe(0.25, 'margin:' + pick(['0 5px', '0 0 0 8px', '4px 0', '0 -4px'])), maybe(0.12, 'border-left:3px solid #244878'), maybe(0.1, 'font-size:14px'), maybe(0.1, 'vertical-align:' + pick(['4px', '-3px', 'top', 'middle'])),
      maybe(0.08, 'text-decoration:underline'), maybe(0.08, sized && kind < 0.88 ? 'position:relative;top:3px' : ''), maybe(0.06, sized ? 'opacity:.6' : ''), maybe(0.05, 'visibility:hidden'), maybe(0.06, 'letter-spacing:3px'), maybe(0.05, 'line-height:24px'), maybe(0.05, 'border-radius:5px'),
    ];
    const display = !sized ? '' : kind < 0.62 ? 'display:inline-block' : kind < 0.78 ? 'display:block' : kind < 0.82 ? 'display:flex' : kind < 0.85 ? 'display:flow-root' : kind < 0.88 ? 'display:none' : 'position:absolute;' + pick(['left:3px', 'right:3px', '']) + ';' + pick(['top:2px', 'bottom:2px', '']);
    const size = sized ? [maybe(0.6, 'width:' + pick([6, 14, 25, 48]) + 'px'), maybe(0.6, 'height:' + pick([5, 9, 13, 22]) + 'px')] : [];
    return 'content:' + pick(['""', '""', '"X"', '"XX"', '"XX X"', '" X"', '"X "', '"XXXXXX"', 'attr(data-t)', '"X" attr(data-t)']) + ';' + [display, ...size, ...decoration].filter(Boolean).join(';');
  };
  const letters = () => pick(['X', 'XX', 'XXX', 'XX X', 'XXXXXX', 'X XX XXX']);
  const child = depth => {
    const kind = next();
    if (kind < 0.4) return letters();
    if (kind < 0.62) return '<b' + maybe(0.5, ' class="&i"') + '>' + letters() + '</b>';
    if (kind < 0.74) return '<kbd' + maybe(0.5, ' class="&"') + ' style="' + maybe(0.5, 'width:' + pick([14, 25, 48]) + 'px') + '">' + maybe(0.6, letters()) + '</kbd>';
    if (kind < 0.8) return '<br>';
    if (kind < 0.86) return '<em class="&i"></em>';
    return depth ? letters() : '<p' + maybe(0.5, ' class="&"') + ' style="' + maybe(0.4, 'margin:' + pick(['5px 0', '0 6px'])) + '">' + run(1) + '</p>';
  };
  const run = depth => Array.from({ length: pick([0, 1, 1, 2, 3]) }, () => pick(['', ' ']) + child(depth)).join('') + maybe(0.2, ' ');
  const cards = Array.from({ length: count }, () => {
    const places = pick([[1, 0], [1, 0], [0, 1], [1, 1]]).map((is, i) => is ? '::' + (i ? 'after' : 'before') : '').filter(Boolean);
    const rules = places.map(place => '&' + place + '{' + rule(false) + '}&i' + place + '{' + rule(true) + '}').join('');
    const style = [
      'width:' + pick([44, 61, 80, 97, 110, 133]) + 'px', maybe(0.5, 'position:relative'), maybe(0.12, 'direction:rtl'), maybe(0.15, 'text-align:' + pick(['center', 'right', 'justify'])), maybe(0.12, 'text-indent:14px'), maybe(0.2, 'padding:3px 9px'),
      maybe(0.1, 'white-space:' + pick(['nowrap', 'pre', 'pre-wrap'])), maybe(0.15, 'display:' + pick(['flex', 'grid', 'inline-block', 'flow-root'])), maybe(0.1, 'height:40px'), maybe(0.1, 'overflow:hidden'), maybe(0.06, 'text-decoration:underline'),
    ].filter(Boolean).join(';');
    return [rules, section(style, run(0), ' data-t="' + letters() + '"').replace('class="&"', next() < 0.75 ? 'class="&"' : 'class="none"')];
  });
  return numbered([...cards, ...rareCards]);
}
