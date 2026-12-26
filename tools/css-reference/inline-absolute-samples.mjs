import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 136];
export const scale = 2.625;
export const inlineAbsoluteStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p{margin:4px}b{position:absolute;font-weight:400}span{background:#e2e8f0}.r{position:relative}'
  + '.dot::after{content:"";position:absolute;top:-3px;right:-5px;width:9px;height:9px;background:#e53e3e}.line::after{content:"";position:absolute;left:0;right:0;bottom:-2px;height:2px;background:#805ad5}'
  + '.under{background:none}.under::before{content:"";position:absolute;inset:4px -3px;z-index:-1;background:#fbd38d}';
const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

const mark = (style, text = '') => '<b style="background:#f6ad55;opacity:.7;' + style + '">' + text + '</b>';
const small = 'width:8px;height:8px;';
/** 기준 상자의 네 모서리와 전체를 덮는 상자 */
const corners = mark(small + 'left:0;top:0') + mark(small + 'right:0;bottom:0') + mark('inset:0;background:#4fd1c5;opacity:.3');
const lines = 'XX XXX XX XXXX X';
/** 무작위 문서에서는 드문 것 */
const cases = [
  '<p>XX <span class="r dot">XX</span> X <span class="r line">XXX</span></p>', '<p style="background:#fefcbf">XX <span class="r under">XX</span> X</p>',
  // 줄이 나뉘면 첫 조각의 왼쪽 위에서 마지막 조각의 오른쪽 아래까지가 기준이다
  ...['XX', 'XXXX', 'XXXXXX', ''].map(text => '<p>' + text + ' <span class="r">' + lines + corners + '</span> X</p>'),
  '<p>XXXXXX XX <span class="r">XX X' + corners + '</span></p>', '<p>XX<br>X <span class="r">X<br>X' + corners + '</span>X</p>', '<p>XXXX <span class="r">XX<br>' + corners + '</span>X</p>',
  ...['right', 'center', 'justify'].map(align => '<p style="text-align:' + align + '">XX <span class="r">' + lines + corners + '</span> X</p>'),
  // 오른쪽에서 왼쪽으로 쓰는 글
  '<p dir="rtl">XX <span class="r">' + lines + corners + '</span> X</p>', '<p dir="rtl">XX <span class="r">XX' + corners + '</span> X</p>', ...['rtl', 'ltr'].map(own => '<p style="direction:' + (own === 'rtl' ? 'ltr' : 'rtl') + '">XX <span class="r" style="direction:' + own + ';border:solid #2f855a;border-width:0 2px 0 6px">XX XXXX XX' + corners + '</span></p>'),
  // 테두리의 안쪽이 기준이다
  ...['border:3px solid #2f855a', 'padding:3px 6px', 'border:solid #2f855a;border-width:1px 2px 3px 4px;padding:1px 2px 3px 4px', 'margin:0 9px', 'margin-left:-12px'].flatMap(style => ['XX', lines].map(text => '<p>X <span class="r" style="' + style + '">' + text + corners + '</span> X</p>')),
  // 글이 없는 요소
  ...['', 'padding:4px', 'border:2px solid', 'margin:0 8px'].flatMap(style => ['X', ''].map(text => '<p>' + text + '<span class="r" style="' + style + '">' + corners + '</span>' + text + '</p>')), '<p>XX <span class="r">' + mark(small + 'left:4px;top:4px') + ' </span>X</p>',
  // 글이 없는 줄과, 강제로 바꾼 줄의 뒤
  ...['', 'text-align:center', 'direction:rtl'].map(style => '<p style="' + style + '">X<br><span class="r">' + mark(small + 'left:0;top:0') + '</span></p>'), '<p>X<br><span class="r">' + corners + '</span><br>X</p>', '<div>X<p>X</p><span class="r">' + corners + '</span></div>',
  '<p>XXXX <span class="r">' + corners + 'XX<br></span>X</p>', '<p>XXXX <span class="r">XX<br>X' + corners + '<br>' + corners + '</span></p>', '<p>XXXX <span class="r">XX<br><br>' + corners + '</span>X</p>', '<p style="text-align:center">XXXX <span class="r" style="font-size:12px">XX<br>' + corners + '</span>X</p>',
  // 줄이 넘어가는 자리에 있는 상자
  ...[corners + 'XXXX', corners + ' XXXX', 'XX ' + corners, ' ' + corners, corners, corners + '<i style="display:inline-block;width:60px;height:9px"></i>'].flatMap(inside => ['XX XXXXXXX', 'XX XXXXXX '].map(text => '<p>' + text + '<span class="r">' + inside + '</span> XXXX</p>')),
  // 강제로 바꾼 줄의 뒤에 상자만 있으면 닫는 쪽의 테두리도 다음 줄에 놓인다
  '<p style="background:#fefcbf"><span class="r" style="border:2px solid #2f855a">XX<br>' + corners + '</span></p>',
  // 화면 픽셀의 절반에 걸치는 자리
  '<p><i style="display:inline-block;padding:2px">X</i><span class="r">' + mark('top:25%;width:9px;height:9px;margin:2px') + '</span></p>', '<p><span class="r under"><i style="display:inline-block;padding:2px">X' + mark(small + 'top:50%;bottom:4px;margin:auto') + '</i></span></p>',
  '<p>XXX XX <span class="r"><span class="r" style="vertical-align:super">XXX XX</span>' + mark(small + 'bottom:calc(50% - 3px)') + '</span></p>', '<p>XX <span class="r">XX' + mark(small + 'right:7.3px;top:.37em') + '</span></p>',
  // 창에 붙은 상자는 줄 안의 요소를 기준으로 삼지 않는다
  '<p>X <span class="r">XX' + mark(small + 'position:fixed;right:0;bottom:0') + '</span></p>',
  // 글이 상자를 넘치거나 빈 요소가 끼어 있을 때, 위치를 정하지 않은 상자가 놓이는 줄과 자리
  ...[
    [10, 'XX@#'], [20, 'X XX@#'], [10, '##@#'], [10, 'XX<span>@</span>#'], [10, '<span style="padding-right:4px">XX</span>@#'], [60, '<span style="padding-right:4px">X<br></span>@#'],
    [10, '<span style="padding-right:4px">XX</span><span style="padding-left:6px">@#</span>'], [10, '<span style="padding:0 4px"></span>@#'], [100, '<span style="padding:0 4px">X<span style="padding:0 4px"></span></span>@X'], [100, 'X <span style="padding:0 4px"></span> @X'],
    [100, 'X <span style="padding:0 4px"> </span>@X'], [100, 'X <span style="padding:0 4px"> @X</span>'], [100, 'X<span style="margin:0 3px"></span><span style="padding:0 4px"></span>@X'], [100, '<span style="padding:0 2px"><span style="padding:0 4px"></span></span>@X'],
    [40, 'XX <span style="padding:0 4px"></span>@XX'], [60, '<span style="padding-right:4px">XX </span>@XX'], [60, 'XX <span></span>@XX'], [60, 'XX <span>@</span>XX'], [40, 'X#<span></span>@#'],
    ['80px;direction:rtl', '<span style="padding-left:4px">XX</span>@ XX'], [60, '<span style="padding-right:20px">XX </span>@XX'], ['60px;white-space:pre-wrap', '<span style="padding-right:4px">XX </span>@XX'],
    // 닫는 쪽의 여백만 줄을 넘으면 여백과 상자가 다음 줄로 간다
    [90, '<span style="padding:0 6px">XX XX@</span>'], [90, '<span style="padding:0 6px">XX XX@</span>#'], [90, '<span style="padding:0 6px">XX XX@</span> X'], [30, '<span style="padding:0 6px">XX@</span>'], ['90px;white-space:nowrap', '<span style="padding:0 6px">XX XX@</span>'],
    ['min-content', '<span style="padding:0 6px">XX@</span>'], ['max-content', '<span style="padding:0 6px">XX@</span>'], ['90px;text-align:right', '<span style="padding:0 6px">XX XX@</span>'], [90, '<span style="padding-right:6px"><span style="padding:0 6px">XX X@</span></span>'], [90, 'XX XX@<span style="border-left:12px solid"></span>'], [10, '<span style="border-left:4px solid">XX XX@</span>'], ['10px;direction:rtl', '<span style="border-right:4px solid">XX XX@</span>'],
  ].map(([width, inside]) => '<div style="width:' + width + (Number(width) ? 'px' : '') + '">' + inside.replaceAll('#', '<i style="display:inline-block">X</i>').replaceAll('@', mark(small)) + '</div>'),
  '<div style="width:0"><span class="r line">XXX XX</span><i style="display:inline-block">X</i></div>',
  // 아주 가는 상자도 1/16픽셀보다 넓으면 한 픽셀을 칠한다
  ...['.07px', '.1px', '.3px'].map(side => '<div style="position:relative;height:20px">' + mark('left:10.4px;height:10px;width:' + side) + mark('left:30.8px;height:10px;border-radius:4px;width:' + side) + mark('left:50px;top:12.3px;width:20px;height:' + side) + '</div>'),
  // 크기를 정하는 방법
  ...['width:100%;height:100%;left:0;top:0', 'width:50%;height:50%;right:0;top:0', 'left:0;right:0;margin:0 auto;top:0;' + small, 'inset:0;margin:auto;' + small, 'left:25%;top:50%;' + small, 'inset:-3px', 'max-width:20px;left:0;right:0;height:4px;top:0'].map(style => '<p>X <span class="r">XXXX' + mark(style) + '</span></p>'),
  // 기준 상자보다 넓은 글은 줄이 나뉜다
  ...['left:0;top:100%', 'left:0;top:100%;white-space:nowrap', 'right:0;top:100%', 'left:0;top:100%;width:max-content', 'left:50%;top:100%;padding:2px'].map(style => '<p>X <span class="r">XXX' + mark(style, 'XX X') + '</span></p>'),
  // 위치를 정하지 않은 상자
  ...['', 'display:block;', 'left:0;', 'top:0;', 'bottom:0;'].map(style => '<p>X <span class="r">XX ' + mark(small + style) + 'X</span> X</p>'),
  // 기준이 되는 요소를 옮기거나 겹쳐 쓴다
  '<p>X <span class="r" style="top:6px;left:9px">XX' + corners + '</span> X</p>', '<p>X <span class="r" style="top:4px">XX <span class="r" style="left:5px;background:#fed7d7">X' + corners + '</span> X</span></p>', '<p>X <span class="r">XX <span style="background:#fed7d7">X' + corners + '</span> X</span></p>',
  '<p>X <span class="r">XX ' + mark('left:0;top:100%;width:40px;height:20px', mark(small + 'right:0;bottom:0;background:#e53e3e')) + '</span></p>',
  // 글 사이의 상자 안에 있는 절대 위치 상자
  ...['', 'position:relative;'].map(style => '<p>X <span class="r">X<i style="display:inline-block;width:30px;height:30px;background:#fed7d7;' + style + '">' + corners + '</i>X</span></p>'), '<p>X <span class="r">X<i style="display:inline-block;background:#fed7d7">XX' + mark(small) + '<br>X</i>X</span></p>',
  '<p>X <span class="r">X<img src="' + image + '" width="24" height="30">' + corners + '</span></p>', '<p>X <span class="r" style="font-size:12px">X' + corners + '</span> <span class="r" style="font-size:24px">X' + corners + '</span></p>',
  ...['super', 'middle', 'top'].map(align => '<p>X <span class="r" style="vertical-align:' + align + ';font-size:12px">XX' + corners + '</span></p>'), '<p style="line-height:0;margin:20px 4px">X <span class="r">XX' + corners + '</span></p>',
  // 층의 순서
  ...['-1', '0', '1'].map(z => '<p style="background:#fefcbf">X <span class="r">XX' + mark('inset:6px -6px;opacity:1;z-index:' + z) + 'X</span> X</p>'), '<p style="background:#fefcbf">X <span class="r" style="z-index:0">XX' + mark('inset:6px -6px;opacity:1;z-index:-1') + 'X</span> X</p>',
  '<p style="background:#fefcbf">X <span class="r" style="opacity:.5">XX' + mark('inset:6px -6px;opacity:1') + 'X</span> X</p>',
  // 자르는 상자와 스크롤 범위
  '<p style="overflow:hidden">X <span class="r">XX' + mark('left:0;top:12px;width:30px;height:40px') + '</span></p>', '<p>X <span class="r">XX' + mark('left:0;top:12px;width:300px;height:200px') + '</span></p>', '<p style="position:relative;overflow:hidden;height:30px">X <span class="r">XX' + mark('left:0;top:12px;width:30px;height:40px') + '</span></p>',
  '<p style="width:90px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">X <span class="r">XX XXXX XX' + corners + '</span></p>', '<p style="width:90px;overflow:auto;white-space:nowrap">X <span class="r">XX XXXX XX' + corners + '</span></p>',
  // 다른 배치 안에 있는 문단
  '<div style="display:flex;height:60px;align-items:center"><p>X <span class="r">XX' + corners + '</span></p><p>X</p></div>', '<div style="display:grid;grid-template-columns:1fr 1fr"><p>X</p><p>X <span class="r dot">XX</span></p></div>', '<div>X <span class="r">XX' + corners + '</span><p>X</p><span class="r">X' + corners + '</span></div>',
  '<p><button style="border:0;padding:4px;font:16px/20px Ahem">X <span class="r">X' + corners + '</span></button></p>', '<ul style="margin:0"><li>X <span class="r">XX' + corners + '</span></li></ul>',
];

/** 줄 안의 요소를 기준으로 절대 위치 상자를 놓은 문서를 무작위로 만든다. */
export function inlineAbsolutePages({ count = 240, seed = 20291229 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const words = ['X', 'XX', 'XX X', 'XXX XX', 'X XX XXX'];
  const lengths = ['0', '4px', '-5px', '7.3px', '25%', '50%', '-10%', '100%', 'calc(50% - 3px)', '-.5em'];
  const side = names => { const name = pick([...names, 'both', '']); return name === 'both' ? names.map(own => own + ':' + pick(lengths.slice(0, 6))).join(';') : name && name + ':' + pick(lengths); };
  const sizes = ['width:8px;height:8px', 'width:50%;height:6px', 'width:14px;height:100%', 'height:5px', 'width:10px', '', 'padding:3px', 'width:9px;height:9px;border-radius:3px'];
  const box = depth => '<b style="' + [side(['left', 'right']), side(['top', 'bottom']), pick(sizes), 'background:' + pick(['#f6ad55', '#4fd1c5', '#fc8181', '#b794f4']), some(.25, ['z-index:-1', 'z-index:0', 'z-index:1']), some(.15, ['margin:auto', 'margin:2px', 'opacity:.6']), some(.1, ['display:flex'])].filter(Boolean).join(';') + '">'
    + (depth && next() < .3 ? text(depth - 1) : some(.3, ['X', 'XX X'])) + '</b>';
  const looks = ['border:2px solid #2f855a', 'padding:2px 5px', 'padding:0 .4em', 'margin:0 6px', 'margin-left:-8px', 'font-size:12px', 'font-size:22px', 'vertical-align:super', 'vertical-align:middle', 'line-height:0', 'background:none', 'color:#c9507a', 'border-left:4px solid #c9507a', 'overflow:hidden'];
  const inline = depth => pick([
    ...Array(3).fill(() => pick(words)), () => '<br>', () => '<img src="' + image + '" width="14" height="10">', () => 'X' + box(0),
    ...Array(4).fill(() => '<span class="' + some(.8, ['r']) + some(.2, [' dot', ' line', ' under']) + '" style="' + [some(.5, looks), some(.2, ['top:4px', 'left:-5px', 'left:10%;bottom:3px', 'z-index:0', 'z-index:1', 'opacity:.5'])].filter(Boolean).join(';') + '">' + (depth ? text(depth - 1) : pick(words)) + (next() < .8 ? box(depth) : '') + (next() < .3 ? pick(words) : '') + '</span>'),
    () => '<i style="display:inline-block;padding:2px;background:#c6f6d5;font-style:normal;' + some(.3, ['position:relative', 'vertical-align:top']) + '">X' + box(0) + '</i>',
  ])();
  const text = depth => Array.from({ length: pick([1, 2, 3]) }, () => inline(depth)).join(pick([' ', '']));
  const block = () => pick([
    ...Array(5).fill(() => '<p>' + text(1) + '</p>'), () => '<p style="text-align:' + pick(['center', 'right', 'justify']) + '">' + text(1) + '</p>', () => '<p style="position:relative;background:#edf2f7">' + text(1) + '</p>',
    () => '<p style="overflow:hidden;height:40px">' + text(1) + '</p>', () => '<div style="display:flex"><p>' + text(1) + '</p><p>' + text(0) + '</p></div>', () => '<div>' + text(1) + '<p>' + text(0) + '</p>' + text(0) + '</div>',
  ])();
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([2, 3]) }, block).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}
