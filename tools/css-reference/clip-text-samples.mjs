import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 104];
export const scale = 2.625;
export const step = 8;
export const clipTextStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p,h6,ul{margin:0;font:inherit}ul{padding:0;list-style:none}b{position:absolute;font-weight:400}i,s{font-style:normal;text-decoration:none}'
  + '.t,.c{-webkit-background-clip:text;background-clip:text;color:transparent}.t{background-image:linear-gradient(90deg,#c9507a,#204080)}.c{background-color:#c9507a}';
const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

const block = (style, inner = 'XX X', name = 't') => '<div class="' + name + '" style="' + style + '">' + inner + '</div>';
const inline = (style, inner = 'XX', name = 't') => '<p>X<span class="' + name + '" style="' + style + '">' + inner + '</span>X</p>';

const cases = [
  // 색과 그러데이션, 층마다 다른 방법
  block(''), block('', 'XX X', 'c'), ...['#204080', '#20408080', 'transparent'].map(color => block('color:' + color)),
  ...['linear-gradient(#c9507a,#204080) text,#e2e8f0', 'linear-gradient(#c9507a,#204080) text,linear-gradient(#e2e8f0,#f6ad55)', 'linear-gradient(#e2e8f0,#e2e8f0) 0 0/20px 20px no-repeat border-box,#c9507a text', 'radial-gradient(#c9507a,#204080) text', 'repeating-linear-gradient(45deg,#c9507a 0 6px,#204080 6px 12px) text', 'conic-gradient(#c9507a,#204080,#c9507a) text', 'linear-gradient(#c9507a,#204080) 4px 3px/30px 9px text', 'linear-gradient(#c9507a80,#20408080) text,linear-gradient(90deg,#f6ad55,#4fd1c5) text']
    .map(value => '<div style="color:transparent;width:120px;height:52px;background:' + value + '">XX X<br>XXX</div>'),
  '<div style="background:#c9507a;-webkit-background-clip:text;color:transparent">X X</div>', '<div style="background:#c9507a;background-clip:text,border-box;color:#204080">X X</div>', '<div style="background-image:linear-gradient(#c9507a,#204080),linear-gradient(#e2e8f0,#f6ad55);background-clip:text,padding-box;border:3px solid #2f855a;color:transparent">X X</div>',
  // 상자의 모양과 넘친 글
  ...['padding:4px 7px', 'padding:4px;border:3px solid #204080', 'border-radius:12px;padding:0 2px', 'width:40px;height:20px', 'width:40px;height:20px;overflow:hidden', 'margin:3.3px 0 0 5.7px', 'width:56px;padding:4px;border-radius:14px;border:2px solid #2f855a', 'opacity:.5', 'text-align:right', 'text-indent:20px', 'letter-spacing:3px', 'direction:rtl;padding-right:5px', 'line-height:12px', 'background-origin:content-box;padding:6px'].map(style => block(style)),
  block('width:50px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis', 'XXXXXX'), block('display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:1;overflow:hidden;width:60px', 'XX XXX XX'),
  // 자손의 글
  ...['<p style="color:#204080">XX</p>', '<p style="margin:5px;background:#f6ad55">XX</p>', '<i style="display:inline-block;background:#f6ad55">X</i>X', '<i style="position:relative;top:5px">X</i>X', '<i style="opacity:.5">X</i>X', '<p style="opacity:.5">XX</p>', '<i style="visibility:hidden">X</i>X', '<img src="' + image + '" width="14" height="10">X', '<b style="left:60px;top:10px">X</b>X', '<b style="left:60px;top:10px" class="c">X</b>X', '<i class="c">X</i>X', '<p class="c">XX</p>', '<p style="overflow:hidden;width:24px;height:12px">XX</p>', '<i style="font-size:24px">X</i>X', '<br>XX', '<i style="color:#2f855a;background:#e2e8f0;padding:0 3px">X</i>X']
    .map(inner => block('position:relative', 'X' + inner)),
  ...['disc', 'decimal'].map(type => '<ul class="t" style="padding-left:30px;list-style:' + type + '"><li>X</li><li style="color:#204080">XX</li></ul>'), '<div class="t" style="display:flex;gap:6px">XX<p>X</p><p style="color:#204080">X</p></div>', '<div class="t" style="display:grid;grid-template-columns:40px 60px">XX<p>X</p></div>',
  // 글에 긋는 선
  ...['underline', 'line-through', 'overline', 'underline double', 'underline #204080'].flatMap(line => [block('text-decoration:' + line, 'X X'), inline('text-decoration:' + line, 'X X')]), '<p style="text-decoration:underline">X<span class="t">XX</span></p>',
  // 줄 안의 요소
  inline(''), inline('', 'XX', 'c'), inline('padding:0 6px'), inline('padding:3px 6px;border:2px solid #2f855a;border-radius:8px'), inline('color:#20408080'), inline('position:relative;top:4px'), inline('opacity:.6'), inline('font-size:22px'), inline('background-color:#e2e8f0;background-clip:border-box'), inline('direction:rtl', 'XX X'),
  inline('', 'XX XXX XXXXX XX XXX'), inline('padding:0 5px', 'XX XXX XXXXX XX XXX'), inline('', 'X<i style="color:#204080">X</i>X'), inline('', 'X<i class="c">X</i>X'), inline('', 'X<i style="display:inline-block;padding:0 3px;background:#f6ad55">X</i>X'), inline('', 'X<img src="' + image + '" width="14" height="10">X'), inline('', 'X<i style="position:relative;top:4px">X</i>X'), '<h6 class="t" style="font-size:24px;line-height:30px">X<span style="color:#204080">X</span> XX</h6>',
  // 글자를 칠하는 색
  ...['#c9507a', 'transparent', 'rgb(32 64 128/.5)', 'currentcolor', 'hsl(150 60% 40%)'].map(value => '<div style="-webkit-text-fill-color:' + value + ';border:2px solid;text-decoration:underline">X <i style="color:#c9507a">X</i></div>'),
  '<div style="-webkit-text-fill-color:#c9507a">X<i style="-webkit-text-fill-color:currentcolor">X</i><i style="-webkit-text-fill-color:initial">X</i><i style="color:#2f855a">X</i></div>', '<ul style="padding-left:30px;list-style:disc;-webkit-text-fill-color:#c9507a"><li>X</li></ul>', '<ul style="padding-left:30px;list-style:decimal;-webkit-text-fill-color:#c9507a"><li>X</li></ul>', '<div style="-webkit-text-fill-color:#c9507a;text-decoration:underline #204080">X X</div>', '<div class="t" style="color:#204080;-webkit-text-fill-color:transparent;border-bottom:3px solid">X X</div>', '<div style="--c:#c9507a;-webkit-text-fill-color:var(--c)">X X</div>', '<button style="font:16px/24px Ahem;border:0;padding:0 6px;background:linear-gradient(#c9507a,#204080) text;color:transparent">X X</button>',
  // 옮기거나 키운 상자와 조건부 규칙
  ...['translate(6px,3px)', 'translate(.4px,.3px)', 'scale(1.23)', 'scale(.83)'].map(value => block('width:90px;transform:' + value, 'XX X XX')), '<div style="transform:scale(1.23);width:90px">X' + block('', 'XX') + '</div>', block('width:90px;transform:translate(.4px,.3px);text-decoration:underline', 'XX X XX'),
  '<style>@supports (background-clip:text){.q{background:#c9507a text;color:transparent}}@supports not (-webkit-background-clip:text){.q{display:none}}</style><p class="q">X X</p>', '<style>@media (width>1px){.q{background:#c9507a;BACKGROUND-CLIP: TEXT !important;color:transparent}}.q{background-clip:border-box}</style><p class="q">X X</p>',
];

/** 글자로 오려 낸 배경을 블록과 줄 안의 요소에 섞은 문서를 무작위로 만든다. */
export function clipTextPages({ count = 230, seed = 20300404 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const colors = ['#c9507a', '#204080', '#2f855a', '#b7791f', '#6b46c1'];
  const paint = () => pick([() => 'background:' + pick(colors), () => 'background:linear-gradient(' + pick(['', '90deg,', '45deg,']) + pick(colors) + ',' + pick(colors) + ')', () => 'background:radial-gradient(' + pick(colors) + ',' + pick(colors) + ')'])();
  const text = () => pick(['X', 'XX', 'XX X', 'XXX', 'X XX X']);
  const look = isInline => [some(.6, [1]) && paint() + ';background-clip:text', some(.45, ['color:transparent', 'color:transparent', 'color:#20408080', 'color:#4fd1c5']), some(.2, ['-webkit-text-fill-color:transparent', '-webkit-text-fill-color:#dd6b20']),
    some(.2, ['text-decoration:underline', 'text-decoration:line-through']), some(.15, ['font-size:24px', 'letter-spacing:2px']), some(.25, isInline ? ['padding:0 4px', 'position:relative;top:3px', 'border:2px solid #718096'] : ['padding:3px 6px', 'margin:2.3px 0 0 6.7px', 'border:2px solid #718096', 'border-radius:9px', 'width:60px', 'opacity:.6', 'overflow:hidden;height:30px'])].filter(Boolean).join(';');
  const run = depth => pick([text, text, () => text() + '<i style="' + look(true) + '">' + (depth ? run(depth - 1) : text()) + '</i>' + pick(['', 'X']), () => '<i style="display:inline-block;' + look(true) + '">' + text() + '</i>X'])();
  const box = depth => '<div style="' + look(false) + '">' + pick([() => run(1), () => run(1), () => depth ? box(depth - 1) : run(1), () => depth ? run(0) + '<p style="' + look(false) + '">' + run(0) + '</p>' : run(0)])() + '</div>';
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([1, 2]) }, () => box(1)).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}

const tall = (height, fill = '#edf2f7') => '<p style="height:' + height + 'px;background:' + fill + '"></p>';
/** 스크롤한 문서와 상자, 소수 자리에 붙은 상자에서 오려 낸 배경 */
export function scrolledPages() {
  const page = (html, y) => ({ html, scroll: [0, y], boxes: [] });
  const box = (html, at) => ({ html, scroll: [0, 0], boxes: [at] });
  return [
    ...[0, 9, 40].flatMap(y => [page(tall(20) + block('', 'XX X<br>XX') + tall(200), y), page(tall(20) + inline('', 'XX XXX XXXXX XX XXX') + tall(200), y)]),
    ...[0, 40, 90].flatMap(y => [page(tall(37) + block('position:sticky;top:3.3px', 'XX X') + tall(300), y), page(tall(37) + '<div style="position:sticky;top:3.3px">' + inline('', 'XX X') + '</div>' + tall(300), y)]),
    ...[[0, 0], [0, 13], [30, 25]].flatMap(at => [box('<ul style="overflow:auto;width:100px;height:60px">' + block('width:140px', 'XX XX X') + inline('', 'XX XX') + tall(120) + '</ul>', at), box('<div class="t">X<ul style="overflow:auto;width:100px;height:60px">XX XX XX' + tall(120) + '</ul></div>', [0, at[1]])]),
    ...[0, 25].map(y => page('<b style="position:fixed;top:10px;left:8px" class="t">XX X</b>' + tall(300), y)),
  ];
}
