import { generator } from './flex-tree-samples.mjs';

export const cell = [72, 60];
const opaque = ['#ff0000', '#0000ff', '#244878', '#c9507a', '#000000'];
const translucent = ['#ff000080', '#24487899', '#000000b3'];
const backgrounds = ['transparent', 'transparent', '#ffe9a8', '#90dbc7'];
const radii = ['8px', '14px', '20px', '50%', '999px', '4px 18px', '20px / 8px', '0px 16px 0px 16px', '3px', '10px 10px 0px 0px'];
const dashes = ['dashed', 'dotted'];

function boxes(count, seed, isRounded, border) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const whole = (low, high) => low + Math.floor(next() * (high - low + 1));
  return Array.from({ length: count }, () => ({ size: [whole(24, 71), whole(20, 59)], radius: isRounded ? pick(radii) : '0px',
    background: pick(backgrounds), sides: border(pick, whole, next) }));
}

/** 네 변이 같은 점선 */
const uniform = (pick, whole, next) => Array(4).fill({ width: whole(1, 9), style: pick(dashes), color: pick(next() < 0.7 ? opaque : translucent) });
/** 변마다 너비와 색, 모양이 다른 테두리. 이어진 변의 색과 모양이 같은 경우도 섞는다. */
const mixed = (pick, whole, next) => {
  const [style, color] = [pick(dashes), pick(next() < 0.7 ? opaque : translucent)];
  return Array.from({ length: 4 }, () => next() < 0.1 ? { width: 0, style: 'none', color }
    : { width: whole(1, 9), style: next() < 0.6 ? style : pick([...dashes, 'solid']), color: next() < 0.6 ? color : pick(opaque) });
};

export const dashSamples = () => [...boxes(160, 20270401, false, uniform), ...boxes(120, 20270402, false, mixed),
  ...boxes(160, 20270403, true, uniform), ...boxes(100, 20270404, true, mixed)];

/** 점선을 쓰는 여러 방법. 글자는 투명하게 두고 상자만 비교한다. */
export const styleCell = [136, 72];
const box = style => '<section style="box-sizing:border-box;width:120px;height:56px;' + style + '"></section>';
const lines = ['XX <mark>XXX</mark>', '<mark>XX XXX XX XXX</mark>', 'X <mark>XXXX XXXXX</mark> X'];
const marks = ['border:1px dashed #244878;padding:2px 6px', 'border-bottom:2px dotted #c9507a', 'border:2px dashed #c9507a;border-radius:8px;padding:0 4px', 'border:4px dotted #244878;background-color:#ffe9a8'];
export const styleCards = [
  ...['border:1px dashed', 'border:2px dotted #c9507a', 'border:medium dashed currentColor;color:#244878', 'border:thick dotted rgb(36 72 120 / .5)', 'border-bottom:1px dashed #244878',
    'border-top:3px dotted #c9507a;border-bottom:3px dashed #244878', 'border-inline-start:6px dotted #244878', 'border:3px dashed #244878;border-style:dashed solid', 'border:4px dotted;border-color:#c9507a #244878',
    'border:2px dashed #244878;border-radius:16px', 'border:2px dashed #244878;border-radius:16px;background-color:#ffe9a8', 'border:6px dotted #c9507a;border-radius:999px', 'border:5px dashed #244878;border-radius:50%',
    'border:3px dashed #244878;border-right:none;border-radius:20px 0 0 20px', 'border:2px dashed #c9507a;overflow:hidden;border-radius:12px;background-color:#90dbc7', 'border:.5px dashed #000', 'border:2.6px dotted #000',
    'border:8px dashed #ff000066', 'border:8px dotted #ff000066;border-radius:24px', 'border:2px dashed #244878;padding:6px;background-color:#ffe9a8', 'border:30px dotted #244878', 'border:30px dashed #244878', 'border:28px solid #244878;border-left-style:dashed'].map(box),
  ...['border:none;border-top:1px dashed #244878', 'border-style:dotted', 'height:20px;border:3px dashed #c9507a'].map(rule => '<div style="padding:10px 0"><hr style="width:120px;margin:0;' + rule + '"></div>'),
  ...['ltr', 'rtl'].flatMap(direction => marks.flatMap(mark => lines.map(line =>
    '<p dir="' + direction + '" style="width:120px">' + line.replace('<mark>', '<mark style="' + mark + '">') + '</p>'))),
];
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0}p{margin:0;font-family:Ahem;font-size:16px;line-height:28px;color:transparent}mark{color:transparent;background-color:transparent}';
