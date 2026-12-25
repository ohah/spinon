import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 136];
export const scale = 2.625;
export const inlineRelativeStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p{margin:4px}';
const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

const stuck = style => '<i style="position:fixed;width:6px;height:6px;background:#38a169' + style + '"></i>';
/** 무작위 문서에서는 드문 것 */
const cases = [
  // 초기화 CSS의 `sub`와 `sup`
  '<p>X<sup style="font-size:75%;line-height:0;position:relative;vertical-align:baseline;top:-.5em">XX</sup>X<sub style="font-size:75%;line-height:0;position:relative;vertical-align:baseline;bottom:-.25em">XX</sub> XX</p>',
  // 흐름을 벗어난 상자의 원래 자리
  ...['', ';display:block'].flatMap(style => [
    '<p>X<span style="position:relative;top:10px;left:20px">X' + stuck(style) + '</span></p>', '<p><span>' + stuck(style) + '</span>X</p>', '<p><span style="border:1px solid #2f855a">' + stuck(style) + 'X</span></p>',
    '<p style="text-align:right">X<span style="position:relative;top:-3px;right:9px">X ' + stuck(style) + 'X</span></p>', '<p dir="rtl">X<span style="position:relative;top:9px;right:9px;padding:0 4px">' + stuck(style) + 'X</span></p>',
  ]),
  '<p><span style="padding:2px 5px">' + stuck('') + '</span></p>',
  // 글자보다 낮은 줄
  ...['X<span></span>', '<span></span>X', 'X<span> </span>', 'X<span style="margin:1px">X</span>', 'X<span style="padding:2px"></span>'].map(html => '<div style="line-height:0">' + html + '</div><div style="line-height:4px;margin-top:20px">' + html + '</div>X'),
  '<p style="line-height:0">XXX XX</p><p>X</p>', '<div style="line-height:0;margin:9px 0"><p>X</p></div>X', '<div style="margin-top:20px">X<p style="line-height:0">X</p>X</div>',
  // 옮긴 거리의 백분율
  '<p style="height:60px">X<em style="position:relative;display:inline-block;font-style:normal;left:30%;top:50%">X</em><span style="position:relative;top:50%">X</span></p>', '<div style="height:80px"><p style="height:50%">X<span style="position:relative;top:50%">X</span></p></div>',
  '<div style="height:80px"><p style="min-height:50%">X<span style="position:relative;top:50%">X</span></p></div>', '<div style="display:grid;height:80px"><p>X<span style="position:relative;top:50%">X</span></p></div>',
  '<p style="height:40px;padding:6px;border:2px solid;box-sizing:border-box">X<span style="position:relative;top:50%;left:50%">X</span></p>', '<p dir="rtl">X<span style="position:relative;left:30px;right:3px">X</span></p>',
  // 줄임표에 가려진 상자 안에서 옮긴 글은 남는다
  '<p style="width:60px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">XX<em style="display:inline-block;font-style:normal">X<span style="position:relative;top:3px;left:-20px">X</span></em></p>',
  // 밑줄은 자신을 그은 요소를 따른다
  '<p><u>XX<span style="position:relative;bottom:9px">XX</span>X</u></p><p><u><span style="position:relative;bottom:6px">X</span>X</u></p><p><u style="position:relative;bottom:3px">X<span style="position:relative;bottom:9px;font-size:12px">X</span></u></p>',
  // 픽셀의 1/64보다 작은 부분은 버린다
  '<p style="margin-left:0"><span style="padding:0 .4em">X</span><span style="position:relative;right:7.3px;background:#bee3f8">X</span></p>', '<p>' + '<span style="position:relative;left:.17px">'.repeat(2) + '<span style="position:relative;left:.17px;padding:0 3px;background:#bee3f8">X' + '</span>'.repeat(3) + '</p>',
  // 문단의 왼쪽으로 나간 둥근 배경
  '<p><span style="position:relative;right:4px;padding:0 .4em;background:#e9d8fd;border-radius:4px">X</span></p><p><span style="position:relative;right:6px;padding:0 .4em;background:#e9d8fd;border-radius:9px">X</span></p>',
  // 이름 없는 상자를 대표하는 글이 아래층에 있어도 상자는 제자리에 있다
  '<p></p><span style="position:relative;z-index:-1"><img src="' + image + '" width="14" height="10"> </span>',
  // 아우트라인은 요소의 층에서 그린다
  '<p><span style="outline:4px solid #805ad5">X<span style="position:relative;z-index:-1;left:6px;outline:4px solid #c9507a">X</span>X</span><span style="outline:4px solid #2f855a">X</span></p>',
  // 겹친 `vertical-align:middle`과 줄바꿈
  '<p>XXX<span style="vertical-align:middle"><span style="vertical-align:middle">X XX<br>XXX</span></span></p>',
];

/** 줄 안의 요소를 옮기거나 반투명하게 한 문서를 무작위로 만든다. */
export function inlineRelativePages({ count = 150, seed = 20291226 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const words = ['X', 'XX', 'XX X', 'XXX XX', 'X XX XXX'];
  const lengths = ['4px', '-3px', '7.3px', '-.5em', '10%', '-5%', '25%', 'calc(5% + 3px)', '0'];
  const place = () => [some(.8, ['top:', 'bottom:']), some(.6, ['left:', 'right:'])].filter(Boolean).map(side => side + pick(lengths)).join(';');
  const layer = () => pick([
    () => 'position:relative;' + place(), () => 'position:relative;' + place(), () => 'position:relative;' + place(),
    () => 'position:relative;top:3px;bottom:9px;left:5px;right:8px', () => 'position:relative',
    () => 'position:relative;' + place() + ';z-index:' + pick(['-1', '0', '1', '2']), () => 'opacity:' + pick(['.5', '.25', '.9']), () => 'opacity:.5;position:relative;' + place(),
  ])();
  const looks = ['background:#bee3f8', 'background:#ffd6e0', 'color:#c9507a', 'color:#2b6cb0;background:#fefcbf', 'border:1px solid #2f855a', 'border-bottom:3px solid #c9507a', 'padding:2px 5px', 'padding:0 .4em;background:#e9d8fd;border-radius:4px',
    'font-size:12px', 'font-size:24px', 'vertical-align:super', 'vertical-align:middle', 'text-decoration:underline', 'text-decoration:line-through #c53030', 'margin:0 6px', 'margin-left:-8px', 'outline:1px solid #3182ce', 'outline:2px solid #805ad5;outline-offset:1px', 'line-height:0', 'visibility:hidden', 'background:linear-gradient(90deg,#f6ad55,#4fd1c5)'];
  const style = depth => [next() < (depth === 2 ? .75 : .5) ? layer() : '', some(.7, looks), some(.3, looks)].filter(Boolean).join(';').replace(/;border-radius:4px(?=.*outline)|(?<=outline.*);border-radius:4px/, '');
  const box = () => pick([
    () => '<img src="' + image + '" width="14" height="10"' + some(.4, [' style="position:relative;top:4px"', ' style="opacity:.5"']) + '>',
    () => '<i style="display:inline-block;width:14px;height:12px;background:#f6ad55;' + some(.4, ['position:relative;left:-6px', 'opacity:.6', 'vertical-align:top']) + '"></i>',
    () => '<em style="display:inline-block;padding:2px;background:#c6f6d5;font-style:normal">X<span style="' + layer() + '">X</span></em>',
  ])();
  const stuck = () => 'X<i style="position:fixed;width:6px;height:6px;background:#38a169' + some(.3, [';display:block']) + '"></i>';
  const inline = depth => pick([
    ...Array(3).fill(() => pick(words)), ...Array(4).fill(() => '<span style="' + style(depth) + '">' + (depth ? text(depth - 1) : pick(words)) + '</span>'), box, stuck, () => '<br>',
    () => pick(['X', 'X ']) + '<span style="' + layer() + pick(['', ';padding:3px;background:#fed7d7']) + '"></span>',
  ])();
  const text = depth => Array.from({ length: pick([1, 2, 3]) }, () => inline(depth)).join(pick([' ', '']));
  const block = () => pick([
    ...Array(4).fill(() => '<p>' + text(2) + '</p>'),
    () => '<p style="height:40px">' + text(2) + '</p>', () => '<p dir="rtl">' + text(0).replace(/ (?=<span[^>]*><\/span>)/g, '') + '</p>', () => '<p style="text-align:' + pick(['center', 'right', 'justify']) + '">' + text(2) + '</p>',
    () => '<p style="line-height:0;margin:12px 4px">' + text(1) + '</p>', () => '<p style="overflow:hidden;height:30px">' + text(2) + '</p>', () => '<p style="width:90px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">' + text(1) + '</p>',
    () => '<div>' + text(1) + '<p>' + text(1) + '</p>' + text(1) + '</div>', () => '<ul style="margin:0"><li>' + text(1) + '</li></ul>',
    () => '<div style="display:flex;height:50px"><p>' + text(1) + '</p><p>' + text(1) + '</p></div>', () => '<div style="position:relative;z-index:0;background:#edf2f7">' + text(2) + '</div>',
  ])();
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([2, 3]) }, block).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}
