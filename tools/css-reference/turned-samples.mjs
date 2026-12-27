import { generator } from './flex-tree-samples.mjs';
import { card, cell, image, page, scale, small, tall, transformStyle } from './transform-samples.mjs';

export { cell, scale };
export const turnedStyle = transformStyle;

/** 규칙마다 섞어 보는 변환 */
const turns = ['rotate(30deg)', 'rotate(90deg)', 'scaleX(-1)', 'skewX(20deg)', 'scale(1.37,.73)'];
const fixed = '<b style="position:fixed;left:0;bottom:0;width:8px;height:8px;background:#204080"></b>';
const cases = [
  // 변환을 읽는 방법
  ...['rotate(45deg)', 'rotate(-12deg)', 'rotate(180deg)', 'rotate(270deg)', 'rotate(.4turn)', 'rotate(1rad)', 'rotate(360deg)', 'rotateZ(15deg)', 'scale(-1)', 'scaleY(-1.33)', 'scaleX(1.53)', 'skewY(15deg)', 'skew(10deg,-15deg)', 'matrix(.8,.3,-.2,1.1,4,2)', 'matrix(-1,0,0,1,0,0)', 'rotateX(40deg)', 'rotateY(180deg)', 'rotateY(50deg)', 'rotateX(40deg) rotateY(30deg)', 'rotate3d(1,1,0,60deg)', 'rotate3d(0,0,0,60deg)', 'rotateX(50deg) translateZ(20px)', 'matrix3d(.9,.2,0,0,-.2,.9,0,0,0,0,1,0,3,4,5,1)', 'rotate(30deg) translate(20px,5px)', 'translate(20px,5px) rotate(30deg)', 'rotate(30deg) scale(.7)', 'scale(1.2,.8) rotate(30deg)', 'rotate(40deg) rotate(10deg)']
    // Chrome은 3차원 함수를 쓴 상자를 따로 그린 그림으로 돌려서 글자가 흐려진다. 글은 넣지 않는다.
    .map(value => card('transform:' + value + ';height:24px', /3d|[XY]\(\d+deg\)|Z\(\d+px/.test(value) && !/skew/.test(value) ? '' : 'XX X')),
  ...['rotate:30deg', 'rotate:x 40deg', 'rotate:1 1 0 60deg', 'scale:-1 1', 'scale:1.4 .8', 'rotate:20deg;scale:1.2;translate:5px 3px;transform:skewX(10deg)'].map(style => card(style)),
  // 넓이가 0이면 그리지 않는다
  ...['scaleX(0)', 'rotateY(90deg)', 'scale(1,0)', 'skew(45deg,45deg)'].map(value => card('transform:' + value)),
  ...['0 0', '100% 100%', 'left', '10px 20%', '-20px 0', '50% 50% 20px'].map(origin => card('transform:rotate(25deg);transform-origin:' + origin)), card('transform:rotateX(40deg);transform-origin:50% 50% 20px'),
  // 변환하기 전에 픽셀에 맞춘다
  ...['rotate(30deg)', 'rotate(90deg)', 'scaleX(-1)', 'scaleY(-1)'].map(value => card('transform:' + value + ';height:20px', small('margin-left:3.3px;position:relative;top:4.6px'))),
  card('transform:rotate(30deg);will-change:transform;height:20px', ''), card('will-change:rotate;height:20px', small('margin-left:3.3px')),
  // 겹쳐 쓴다
  card('transform:rotate(20deg);height:30px', card('transform:rotate(25deg);margin:2px', small())), card('transform:scaleX(-1);height:30px', card('transform:scaleX(-1);margin:2px', small())), card('transform:scale(1.33);height:30px', card('transform:rotate(-20deg);margin:2px', 'X')), card('transform:rotate(20deg);height:30px', card('transform:translate(.4px,3px);margin:2px', 'X')),
  // 쌓임 맥락과 기준 상자
  card('transform:rotate(10deg);height:24px', '<b style="right:0;bottom:0;width:6px;height:6px;background:#c9507a"></b>' + fixed), card('rotate:0deg;height:24px', fixed), card('transform:rotate(10deg)', small('position:relative;z-index:-1')),
  card('transform:rotate(10deg);height:20px') + card('margin-top:-14px;background:#f6ad55;height:20px'), '<div style="height:60px;position:relative"><b style="left:50%;top:50%;transform:translate(-50%,-50%) rotate(-15deg);background:#f6ad55">XXX</b></div>',
  // 배경과 테두리, 모서리, 그림자, 아우트라인, 그러데이션
  ...turns.flatMap(value => ['border:2px solid #204080', 'border:1px solid #204080', 'border-left:3px solid #204080', 'border:solid #204080;border-width:0 3px 3px 0', 'border:4px solid;border-color:#204080 #c9507a #2f855a #dd6b20', 'border:3px dashed #204080', 'border:5px double #204080', 'border-radius:8px', 'border-radius:8px;border:3px solid #204080', 'border-radius:50%', 'box-shadow:0 2px 8px #0008', 'box-shadow:5px 3px 0 1px #0006', 'outline:2px solid #c9507a;outline-offset:2px', 'background:linear-gradient(90deg,#204080,#c9507a)', 'opacity:.6']
    .map(style => card('height:24px;transform:' + value + ';' + style, ''))),
  card('height:0;width:0;border:12px solid transparent;border-top-color:#204080;background:none;transform:rotate(30deg)', ''), card('height:16px;width:16px;background:none;border:solid #204080;border-width:0 3px 3px 0;transform:rotate(45deg)', ''), card('height:16px;width:16px;background:#fff;box-shadow:0 0 6px #0008;transform:rotate(45deg)', ''),
  card('height:24px;border:1px solid #204080;transform:rotate(30deg) scale(.6)', ''), card('height:24px;border-radius:12px 4px/6px 10px;border:3px dotted #204080;transform:rotate(30deg)', ''), card('height:24px;border-radius:8px;box-shadow:0 4px 10px 2px #0008;transform:rotate(30deg)', ''), card('height:24px;box-shadow:inset 0 0 8px #204080;transform:rotate(30deg)', ''), card('height:24px;box-shadow:inset 3px 2px 0 #204080;transform:rotate(30deg)', ''),
  ...['linear-gradient(#204080,#c9507a) 0 0/10px 6px', 'radial-gradient(#204080,#c9507a)', 'conic-gradient(from 13deg,#204080,#c9507a)', 'repeating-linear-gradient(37deg,#204080,#f6ad55 5px,#204080 9.7px)', 'linear-gradient(90deg,#c9507a 41%,#e2e8f0 41%) no-repeat 4px 3px/40px 12px'].flatMap(value => ['rotate(30deg)', 'scaleX(-1)'].map(turn => card('height:24px;background:' + value + ';transform:' + turn, ''))),
  card('height:24px;border-radius:9px;background:linear-gradient(#204080,#c9507a);transform:rotate(30deg)', ''), card('height:24px;border:4px solid #0004;background:linear-gradient(#204080,#c9507a) padding-box;transform:rotate(30deg)', ''), card('color:transparent;background:linear-gradient(90deg,#204080,#c9507a);background-clip:text;transform:rotate(20deg)'),
  // 자르기. 같은 변환 안에서 자르면 가장자리가 한 번만 흐려진다
  ...turns.flatMap(value => [card('height:24px;overflow:hidden;transform:' + value, small('margin:-4px;width:50px;height:40px')), card('height:24px;overflow:hidden;border-radius:7px;transform:' + value, small('width:90px;height:40px')), card('height:24px;overflow:hidden', small('margin:3px;width:70px;height:14px;transform:' + value))]),
  card('height:34px;overflow:hidden;transform:rotate(20deg)', card('margin:4px;height:20px;overflow:hidden;transform:rotate(20deg)', small('width:90px;height:40px'))), card('height:34px;overflow:hidden;border-radius:9px', small('width:90px;height:30px;transform:rotate(12deg)')),
  // 글과 밑줄, 인라인 요소, 목록, 이미지, 버튼
  ...turns.flatMap(value => ['<u>XX</u> X', 'X<span style="background:#f6ad55;padding:0 3px;border:1px solid #204080">X</span>', 'X<i style="display:inline-block;background:#f6ad55">X</i>', '<img src="' + image + '" width="14" height="10">', '<img src="' + image + '" style="width:30px;height:20px;border-radius:6px;border:2px solid #204080">'].map(inner => card('transform:' + value, inner))),
  ...turns.map(value => '<ul style="margin:0;transform:' + value + '"><li>X</li><li>XX</li></ul>'), '<ol style="margin:0;transform:rotate(12deg)"><li>X</li><li>XX</li></ol>', '<ul style="margin:0;list-style:circle;transform:rotate(12deg)"><li>X</li></ul>', '<ul style="margin:0;list-style:square;transform:rotate(12deg)"><li>X</li></ul>',
  ...turns.map(value => '<p>X<i style="display:inline-block;background:#f6ad55;transform:' + value + '">X</i>X</p>'), '<p>X <img style="transform:rotate(30deg)" src="' + image + '" width="14" height="10"> X</p>', '<p>X<span style="transform:rotate(30deg);background:#e2e8f0">X</span>X</p>',
  ...turns.map(value => '<button style="font:16px/24px Ahem;transform:' + value + '">X</button>'), card('width:90px;text-decoration:underline;transform:rotate(12deg)', '&nbsp;X&nbsp;'), card('transform:rotate(12deg);overflow:hidden;white-space:nowrap;text-overflow:ellipsis', 'XXXXXXXXX'),
  // 불투명한 자식이 모두 가린 배경은 칠하지 않는다. 칠했으면 흐려진 가장자리에서 비친다
  ...[['', ''], ['', 'opacity:.99'], ['', 'border-radius:2px'], ['', 'position:relative'], ['', 'overflow:hidden'], ['', 'isolation:isolate'], ['', 'margin-left:-4px;width:70px'], ['', 'width:59px'], ['', 'height:19px'], ['', 'background:linear-gradient(#204080,#4fd1c5)'], ['', 'background:linear-gradient(#204080,#4fd1c580)'], ['', 'background:linear-gradient(#204080,#4fd1c5) no-repeat'], ['', 'background-clip:content-box;padding-left:1px;width:59px'], ['', 'visibility:hidden'], ['border:2px solid #2f855a', ''], ['border:2px solid #2f855a', 'margin:-2px;width:64px;height:24px'], ['border:2px solid #2f855acc', ''], ['border:6px double #2f855a', ''], ['border:solid #2f855a;border-width:2px 2px 2px 0', ''], ['border:2px solid #2f855a;padding:1px', ''], ['border:2px solid #2f855a;background-clip:padding-box', ''], ['padding:3px;background-clip:content-box', ''], ['box-shadow:0 2px 0 #0004', ''], ['overflow:hidden', ''], ['overflow:auto', ''], ['border-radius:3px', ''], ['background:linear-gradient(#f6ad55,#fc8181)', ''], ['display:flex', ''], ['opacity:.7', '']]
    .map(([outer, inner]) => card('height:20px;background:#f6ad55;transform:rotate(30deg);' + outer, '<div style="width:60px;height:20px;background:#204080;' + inner + '"></div>')),
  ...[3, 4, 5].map(depth => card('background:#f6ad55;transform:rotate(30deg)', '<div>'.repeat(depth - 1) + '<div style="height:20px;background:#204080"></div>' + '</div>'.repeat(depth - 1))), card('background:#f6ad55;transform:rotate(30deg)', '<div style="height:0;background:#4fd1c5"></div><div style="height:20px;background:#204080"></div>'), card('background:#f6ad55;transform:rotate(30deg)', '<div style="height:4px"></div><div style="margin-top:-4px;height:20px;background:#204080"></div>'), card('background:#f6ad55;height:20px;transform:rotate(30deg)', '<i style="display:inline-block;width:60px;height:24px;background:#204080"></i>'),
  // 문서 전체와 다른 배치, 스크롤 범위
  '<style>html{background:#fff}body{height:100px;background:#ffe9a8;transform:rotate(3deg)}</style>' + card('', 'XX'), '<div style="display:flex;gap:4px"><div class="s" style="transform:rotate(45deg)"></div><div class="s" style="transform:scaleY(-2)"></div><div class="s"></div></div>',
  // 돌린 스크롤 상자
  ...['rotate(12deg)', 'scaleX(-1)'].map(value => '<div style="overflow:auto;width:80px;height:50px;margin:30px;background:#e2e8f0;transform:' + value + '"><div style="width:60px;height:30px;background:#c9507a"></div></div>'),
  card('transform:translate(120px,100px) rotate(30deg)'), card('width:200px;transform:rotate(90deg)'), card('transform:rotate(200deg);transform-origin:0 0'), '<div style="position:relative;height:40px"><b style="right:0;top:0;width:60px;height:12px;background:#c9507a;transform:rotate(45deg)"></b></div>',
];

/** 돌리고 기울이고 뒤집은 상자와 글을 섞은 문서를 무작위로 만든다. */
export function turnedPages({ count = 420, seed = 20301227 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const lengths = ['0', '4px', '-5px', '7.3px', '25%', '-50%'];
  const angles = ['3deg', '-7deg', '15deg', '30deg', '45deg', '-60deg', '90deg', '180deg', '270deg', '200deg'];
  const turn = () => pick([
    ...Array(5).fill(() => 'rotate(' + pick(angles) + ')'), () => 'scale' + pick(['X', 'Y']) + '(' + pick(['-1', '1.33', '.77', '-.93']) + ')', () => 'skew' + pick(['X', 'Y']) + '(' + pick(['8deg', '-20deg', '35deg']) + ')',
    () => 'translate(' + pick(lengths) + ',' + pick(lengths) + ') rotate(' + pick(angles) + ')', () => 'rotate(' + pick(angles) + ') scale(' + pick(['.77', '1.27', '1.6,.8']) + ')', () => 'translate(' + pick(lengths) + ',' + pick(lengths) + ')', () => 'scale(' + pick(['.77', '1.27']) + ')',
  ])();
  const move = () => 'transform:' + turn() + some(.25, [';transform-origin:0 0', ';transform-origin:100% 30%', ';transform-origin:12px 5px']);
  const looks = ['border:2px solid #2f855a', 'border-bottom:3px solid #2f855a', 'border:solid #2f855a;border-width:3px 0 0 3px', 'padding:3px', 'padding:2.5px 4px', 'border-radius:5px', 'opacity:.6', 'overflow:hidden', 'box-shadow:0 2px 4px #0006', 'outline:1px solid #c9507a', 'background:linear-gradient(#f6ad55,#fc8181)', 'text-decoration:underline', 'height:22px', 'position:relative;left:3.3px'];
  const colors = ['#e2e8f0', '#f6ad55', '#4fd1c5', '#fc8181', '#b794f4'];
  const box = depth => '<div style="' + ['background-color:' + pick(colors), 'width:' + pick(['40px', '55.5px', '75%', '90px']), 'margin:' + pick(['2px', '6.3px 0 0 9.7px', '20px 0 0 30px', '3px auto']), some(.6, [1]) && move(), some(.5, looks), some(.3, looks)].filter(Boolean).join(';') + '">'
    + (depth ? content(depth - 1) : pick(['', 'X', 'XX X'])) + '</div>';
  const content = depth => pick([
    ...Array(3).fill(() => box(depth)), () => pick(['X', 'XX X', 'XXX']), () => 'X' + box(depth) + 'X', () => 'X <i style="display:inline-block;background:' + pick(colors) + ';' + move() + '">X</i> X', () => '<b style="background:' + pick(colors) + ';width:9px;height:7px;right:' + pick(['0', '4px']) + ';top:3px"></b>' + pick(['X', 'XXX']), () => '<img src="' + image + '" style="' + move() + '" width="24" height="15">',
  ])();
  const block = () => pick([...Array(4).fill(() => box(2)), () => '<div style="margin:4px">' + content(1) + '</div>', () => '<div style="display:flex">' + box(1) + box(0) + '</div>', () => '<div style="overflow:hidden;height:54px;background:#edf2f7">' + box(1) + '</div>'])();
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([1, 2]) }, block).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}

/** 배율이 큰 화면에서는 파일이 커지지 않도록 하나씩 걸러 비교한다. */
export const phonePages = () => turnedPages().filter((_, i) => i % 2 === 0);

/** 스크롤한 문서와 상자 안에서 돌린 상자 */
export function scrolledTurnedPages() {
  const inside = (html, at) => ({ html, scroll: [0, 0], boxes: [at] });
  return [
    ...turns.flatMap(value => [0, 17, 90].map(y => page(tall(20) + card('height:30px;transform:' + value, 'X<u>X</u>') + tall(300, '#a9d18e'), y))),
    ...turns.flatMap(value => [[0, 0], [0, 25], [30, 60]].map(at => inside('<ul style="overflow:auto;width:100px;height:70px;background:#f4b183">' + card('width:120px;height:30px;transform:' + value, 'XX') + tall(130, '#a9d18e') + '</ul>', at))),
    // 돌린 스크롤 상자
    ...['rotate(90deg)', 'scaleX(-1)', 'rotate(20deg)'].flatMap(value => [[0, 0], [0, 25], [30, 60]].map(at => inside('<ul style="overflow:auto;width:100px;height:70px;margin:20px 0 0 40px;background:#f4b183;transform:' + value + '">' + card('width:120px;height:30px', 'XX') + tall(130, '#a9d18e') + '</ul>', at))),
    ...['rotate(20deg)', 'scaleY(-1)'].flatMap(value => [0, 25].map(y => page(tall(20) + card('height:60px;transform:' + value, '<b style="position:fixed;left:4px;bottom:0;background:#f6ad55">X</b>') + tall(200), y))),
    ...['rotate(45deg)', 'translate(-50%,-50%) rotate(20deg)'].flatMap(value => [0, 25].map(y => page('<b style="position:fixed;left:50%;top:50%;background:#f6ad55;transform:' + value + '">XX</b>' + tall(300), y))),
    ...['translate(30px,90px) rotate(30deg)', 'rotate(90deg)', 'skewY(50deg)'].map(value => page(tall(120) + card('height:40px;width:150px;transform:' + value, 'XX'), 1000)),
  ];
}
