import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 136];
export const scale = 2.625;
export const transformStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p{margin:4px}b{position:absolute;font-weight:400}i{font-style:normal}'
  + '.c{margin:12.3px 0 0 20.7px;width:60px;background:#e2e8f0}.s{width:12px;height:9px;background:#c9507a}';
export const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

export const card = (style, inner = 'XX X') => '<div class="c" style="' + style + '">' + inner + '</div>';
export const small = (style = '') => '<div class="s" style="' + style + '"></div>';
const fixed = '<b style="position:fixed;left:0;bottom:0;width:8px;height:8px;background:#204080"></b>';
/** 무작위 문서에서는 드문 것 */
const cases = [
  // 옮기기. 정수 픽셀이 아니면 가장자리가 흐려진다
  ...['translate(10px,4px)', 'translate(.3px,.4px)', 'translate(-50%,-50%)', 'translate(50%)', 'translateX(33%)', 'translateY(-7.5px)', 'translate3d(3px,2px,9px)', 'translateZ(5px)', 'translate(0)', 'matrix(1,0,0,1,6,3.5)', 'translate(calc(50% - 7px),1em)', 'rotate(0deg) translate(4px)']
    .map(value => card('transform:' + value)),
  ...['translate:6px 3.3px', 'translate:-25%', 'scale:1.23', 'scale:.83;translate:4px', 'translate:3px;scale:1.53;transform:translate(2px,2px)', 'rotate:0deg'].map(style => card(style)),
  // 키우기
  ...['scale(1.53)', 'scale(.93)', 'scale(1.13)', 'scale(.53)', 'scale(2)', 'scale(1)', 'scale(0)', 'scale3d(1.23,1.23,1)', 'translate(3px) scale(1.43) translate(-3.3px,2px)', 'matrix(1.23,0,0,1.23,4,1)'].map(value => card('transform:' + value)),
  ...['0 0', '100% 100%', 'left', 'bottom right', '10px 20%', '-20px 0'].map(origin => card('transform:scale(1.33);transform-origin:' + origin)),
  // 원점의 소수는 옮기기만 할 때 자손에 이어진다
  ...['translate(1px)', 'translate(.4px)', 'scale(1.23)', 'translate(0)'].map(value => card('transform:' + value + ';height:20px', small('margin-left:3.3px;position:relative;top:4.6px'))),
  ...['transform', 'translate', 'scale', 'opacity', 'filter'].map(name => card('height:20px;will-change:' + name, small('margin-left:3.3px;position:relative;top:4.6px'))), card('will-change:transform;transform:translate(.4px)'),
  // `will-change`의 이름마다 안쪽의 고정한 상자와 뒤로 보낸 상자가 놓이는 자리가 다르다
  ...['transform', 'translate', 'rotate', 'scale', 'perspective', 'transform-style', 'offset-path', 'filter', 'backdrop-filter', 'contain', 'opacity', 'isolation', 'position', 'clip-path', 'mask', 'mask-image', 'mix-blend-mode', 'view-transition-name', 'color', 'top, transform', 'scroll-position', 'contents']
    .map(name => card('height:24px;will-change:' + name, fixed + small('position:relative;z-index:-1'))),
  // 겹쳐 쓴다
  card('transform:scale(1.23)', card('transform:scale(.73);margin:2px', small())), card('transform:translate(.4px)', card('transform:translate(.6px);margin:2px', small())), card('transform:scale(2);transform-origin:0 0', card('transform:scale(.53);margin:1px;width:30px')),
  // 쌓임 맥락과 기준 상자
  card('transform:translate(5px);height:24px', '<b style="right:0;bottom:0;width:6px;height:6px;background:#c9507a"></b>' + fixed), card('will-change:transform;height:24px', fixed), card('transform:translate(5px)', small('position:relative;z-index:-1')), card('', small('position:relative;z-index:-1')),
  card('transform:translate(4px);height:20px') + card('margin-top:-14px;background:#f6ad55;height:20px'), card('position:relative;z-index:1;height:20px') + card('margin-top:-14px;background:#f6ad55;height:20px;transform:translate(4px)'),
  '<div style="height:60px;position:relative"><b style="left:50%;top:50%;transform:translate(-50%,-50%);background:#f6ad55">XXX</b></div>', '<div style="overflow:hidden;height:40px;background:#edf2f7">' + card('transform:translate(30px,10px)', fixed + 'XX') + '</div>',
  // 테두리와 모서리, 그림자, 아우트라인, 그러데이션
  ...['translate(.5px,.5px)', 'scale(1.33)', 'scale(.73)'].flatMap(value => ['border:2px solid #204080', 'border-left:3px solid #204080', 'border-radius:6px', 'border-radius:6px;border:2px solid #204080', 'box-shadow:0 2px 4px #0008', 'box-shadow:3px 2px 0 2px #204080', 'outline:2px solid #204080', 'background:linear-gradient(90deg,#204080,#c9507a)']
    .map(style => card('height:24px;transform:' + value + ';' + style, ''))),
  ...['box-shadow:inset 0 0 6px #204080', 'border-radius:8px;box-shadow:0 4px 8px #0008', 'background:linear-gradient(90deg,#204080,#c9507a) 0 0/10px 6px', 'background:radial-gradient(#204080,#c9507a)', 'background:conic-gradient(#204080,#c9507a)', 'outline:2px solid #204080;border-radius:4px', 'opacity:.5', 'border:3px double #204080'].map(style => card('height:24px;transform:scale(1.23);' + style, '')),
  // 자르기
  ...['translate(.5px,.3px)', 'scale(1.23)', 'translate(4px,2px)'].flatMap(value => [card('height:20px;overflow:hidden;transform:' + value, small('margin:-4px;width:70px;height:14px')), card('height:20px;overflow:hidden', small('margin:3px;width:70px;transform:' + value)), card('height:20px;overflow:hidden;border-radius:7px;transform:' + value, small('width:70px'))]),
  // 글과 밑줄, 인라인 요소, 목록, 이미지
  ...['translate(.4px,.3px)', 'scale(1.23)', 'scale(.83)'].flatMap(value => ['<u>XX</u> X', 'X<span style="background:#f6ad55;padding:0 3px">X</span>', 'X<i style="display:inline-block;background:#f6ad55">X</i>', '<img src="' + image + '" width="14" height="10"> X', 'XXXX XXXX X'].map(inner => card('transform:' + value, inner))),
  ...['scale(1.13)', 'translate(3.5px,1px)'].map(value => '<ul style="margin:0;transform:' + value + '"><li>X</li><li>XX</li></ul>'), '<ol style="margin:0;transform:scale(1.13)"><li>X</li><li>XX</li></ol>',
  // 밑줄의 양 끝과 획을 피한 자리
  ...['translate(.4px)', 'translate(.6px)', 'scale(1.23)'].map(value => card('width:90px;text-decoration:underline;transform:' + value, '&nbsp;X&nbsp;')),
  card('transform:scale(.73);overflow:hidden;white-space:nowrap;text-overflow:ellipsis', 'XXXXXXXXX'),
  // 줄 안의 요소에는 적용하지 않고 글 사이의 상자에는 적용한다
  '<p>X<span style="transform:scale(.83);background:#e2e8f0">X</span>X</p>', ...['translateY(-3.3px)', 'scale(.83)', 'translate(50%)'].map(value => '<p>X<i style="display:inline-block;background:#f6ad55;transform:' + value + '">X</i>X</p>'), '<p>X <img style="transform:scale(1.53)" src="' + image + '" width="14" height="10"> X</p>',
  // 옮긴 스크롤 상자. 내용과 창을 픽셀에 맞추는 방법이 다르고, 둥근 창은 덮인 비율대로 자른다
  ...['translate(.2px,.2px)', 'translate(.5px,.5px)', 'translate(.7px,.7px)', 'translate(.2px,.2px);border-radius:9px', 'translate(.7px,.7px);border-radius:9px', 'translate(.4px,.4px);border:3px solid #2f855a']
    .map(value => '<ul style="margin:0;padding:0;overflow:auto;width:100px;height:60px;background:#f4b183;transform:' + value + '"><div style="width:140px;height:30px;background:#204080"></div><div style="width:60px;height:90px;background:#c9507a"></div></ul>'),
  // 불투명한 테두리 밑에는 배경 그림을 칠하지 않는다
  ...['translate(.4px,.4px)', 'scale(1.33)'].map(value => card('height:24px;border:2px solid #2f855a;background:linear-gradient(#f6ad55,#fc8181);transform:' + value, '')),
  // 기본 모양의 버튼과 문서 전체
  ...['translate(.5px,.3px)', 'scale(1.23)', 'scale(.83)'].map(value => '<button style="font:16px/24px Ahem;transform:' + value + '">X</button>'), '<button disabled style="font:16px/24px Ahem;transform:scale(1.43)">X</button>',
  ...['translate(9px,4px)', 'scale(.83)'].map(value => '<style>html{background:#fff}body{height:100px;background:#ffe9a8;transform:' + value + '}</style>' + card('', 'XX')),
  // 다른 배치 안에 있는 상자와 스크롤 범위
  '<div style="display:flex;gap:4px"><div class="s" style="transform:translateY(6px)"></div><div class="s" style="transform:scale(1.53)"></div><div class="s"></div></div>', card('transform:translate(120px,100px)'), card('transform:scale(4);transform-origin:0 0'), card('transform:translate(-90px)'), '<div style="height:40px;overflow:auto">' + card('transform:translate(100px,60px)', '') + '</div>',
];

/** 옮기고 키운 상자와 글을 섞은 문서를 무작위로 만든다. */
export function transformPages({ count = 299, seed = 20300110 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const lengths = ['0', '4px', '-5px', '7.3px', '.5px', '25%', '-50%', 'calc(50% - 3px)', '.5em'];
  // 글의 기준선이 정확히 반 픽셀에 놓이면 Chrome도 화면의 자리에 따라 올리기도 하고 내리기도 하므로 그런 배율은 피한다.
  const ratios = ['.57', '.77', '.93', '1.13', '1.27', '1.43', '2'];
  const move = () => 'transform:' + pick([
    ...Array(3).fill(() => 'translate(' + pick(lengths) + ',' + pick(lengths) + ')'), () => 'translateY(' + pick(lengths) + ')', ...Array(2).fill(() => 'scale(' + pick(ratios) + ')'), () => 'translate(' + pick(lengths) + ') scale(' + pick(ratios) + ')', () => 'scale(' + pick(ratios) + ') translate(' + pick(lengths) + ',' + pick(lengths) + ')',
  ])() + some(.25, [';transform-origin:0 0', ';transform-origin:100% 30%', ';transform-origin:12px 5px']);
  const looks = ['border:2px solid #2f855a', 'border-bottom:3px solid #2f855a', 'padding:3px', 'padding:2.5px 4px', 'border-radius:5px', 'opacity:.6', 'overflow:hidden', 'box-shadow:0 2px 4px #0006', 'outline:1px solid #c9507a', 'background:linear-gradient(#f6ad55,#fc8181)', 'position:relative;z-index:1', 'position:relative;left:3.3px', 'text-align:center'];
  const colors = ['#e2e8f0', '#f6ad55', '#4fd1c5', '#fc8181', '#b794f4'];
  const box = depth => '<div style="' + ['background-color:' + pick(colors), 'width:' + pick(['40px', '55.5px', '75%', '90px']), 'margin:' + pick(['2px', '6.3px 0 0 9.7px', '-4px 0 0 12px', '3px auto']), some(.55, [1]) && move(), some(.5, looks), some(.25, looks), some(.25, ['height:22px', 'height:30.4px'])].filter(Boolean).join(';') + '">'
    + (depth ? content(depth - 1) : pick(['', 'X', 'XX X'])) + '</div>';
  const content = depth => pick([
    ...Array(3).fill(() => box(depth)), () => pick(['X', 'XX X', 'XXX']), () => 'X' + box(depth) + 'X', () => 'X <i style="display:inline-block;background:' + pick(colors) + ';' + move() + '">X</i> X', () => '<b style="background:' + pick(colors) + ';width:9px;height:9px;' + pick(['right:0;top:0', 'left:50%;top:50%', 'left:0']) + ';' + (some(.6, [1]) && move()) + '"></b>XX', () => '<img src="' + image + '" width="14" height="10" style="' + move() + '">',
  ])();
  const block = () => pick([...Array(4).fill(() => box(2)), () => '<div style="margin:4px">' + content(1) + '</div>', () => '<div style="display:flex">' + box(1) + box(0) + '</div>', () => '<div style="overflow:hidden;height:44px;background:#edf2f7">' + box(1) + '</div>'])();
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([1, 2]) }, block).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}

export const tall = (height, fill = '#bee3f8', style = '') => '<p style="margin:0;height:' + height + 'px;background:' + fill + ';' + style + '"></p>';
const bar = (style, text = 'XX') => '<h6 style="' + style + '">' + text + '</h6>';
export const page = (html, y) => ({ html, scroll: [0, y], boxes: [] });
const box = (html, at) => ({ html, scroll: [0, 0], boxes: [at] });
export const scrolledStyle = transformStyle + 'h6{margin:0;font:10px/16px Ahem;position:sticky;background:#c9507a;color:#ffe9a8}ul,li{margin:0;padding:0;list-style:none}';

/** 스크롤한 문서와 상자 안에서 옮기고 키운 상자. `sticky` 상자와 화면에 고정한 상자도 섞는다. */
export function scrolledPages() {
  // Chrome은 붙은 상자와 고정한 상자를 층에 따로 그리면서 층의 크기를 올린다. 크기가 정수가 되는 배율만 섞는다.
  const moves = ['translate(5px,-3px)', 'translate(.4px,.3px)', 'scale(2)', 'scale(.77)'];
  return [
    ...moves.flatMap(value => [0, 17, 90].map(y => page(tall(20) + card('height:30px;transform:' + value, 'X<u>X</u>') + tall(300, '#a9d18e'), y))),
    // 변환한 상자 안의 붙은 상자와, 붙은 상자 안의 변환한 상자
    ...moves.flatMap(value => [0, 40, 1000].map(y => page('<div style="transform:' + value + '">' + tall(30) + bar('top:8px') + tall(120, '#a9d18e') + '</div>' + tall(160), y))),
    ...moves.flatMap(value => [0, 41].map(y => page(tall(37) + bar('top:3px', '<i style="display:inline-block;background:#204080;transform:' + value + '">X</i>X') + tall(300, '#a9d18e'), y))),
    ...moves.flatMap(value => [0, 41].map(y => page(tall(37) + bar('top:3px;transform:' + value, 'XX') + tall(300, '#a9d18e'), y))),
    // 스크롤 상자 안에서 옮긴 상자와, 옮긴 스크롤 상자
    ...moves.flatMap(value => [[0, 0], [0, 25], [30, 60]].map(at => box('<ul style="overflow:auto;width:100px;height:70px;background:#f4b183">' + card('width:120px;height:30px;transform:' + value, 'XX') + tall(130, '#a9d18e') + '</ul>', at))),
    ...['translate(5px,-3px)', 'translate(.4px,.3px)', 'scale(2)', 'scale(1.27)'].flatMap(value => [[0, 0], [0, 25], [30, 60]].map(at => box('<ul style="overflow:auto;width:100px;height:70px;background:#f4b183;border-radius:9px;transform:' + value + '">' + card('width:120px;height:30px', 'XX') + tall(130, '#a9d18e') + '</ul>', at))),
    // 화면에 고정한 상자는 변환한 상자 안에서 함께 스크롤한다.
    ...['transform:translate(5px,3px)', 'will-change:transform', 'opacity:.9', 'transform:scale(2)'].flatMap(style => [0, 25].map(y => page(tall(20) + card('height:60px;' + style, '<b style="position:fixed;left:4px;bottom:0;background:#f6ad55">X</b>') + tall(200), y))),
    ...['translate(5px,3px)', 'translate(-50%,-50%) scale(2)'].flatMap(value => [0, 25].map(y => page('<b style="position:fixed;left:50%;top:50%;background:#f6ad55;transform:' + value + '">XX</b>' + tall(300), y))),
    // 문서의 크기는 옮긴 상자까지 담는다.
    ...['translate(30px,90px)', 'scale(1.43)', 'translate(-60px,-80px)'].map(value => page(tall(120) + card('height:40px;width:150px;transform:' + value, 'XX'), 1000)),
  ];
}
