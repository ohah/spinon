import { generator } from './flex-tree-samples.mjs';

export const cell = [48, 44];
const opaque = ['#ff0000', '#0000ff', '#244878', '#c9507a', '#000000', '#90dbc7', '#808080'];
const translucent = ['#ff000080', '#0000ff40', '#24487899', '#000000b3'];
const backgrounds = ['transparent', '#ffe9a8', '#90dbc7', '#244878', '#c9507a66'];
const shapes = ['solid', 'inset', 'outset', 'groove', 'ridge', 'double'];

/** 모서리의 반지름. 원, 모서리마다 다른 원, 타원, 백분율을 차례로 만든다. 변보다 긴 값도 섞는다. */
function corners(next, kind) {
  const long = () => 1 + Math.round(next() * 26 * 4) / 4 + 'px';
  const radius = () => next() < 0.15 ? '0px' : long();
  const four = value => Array.from({ length: 4 }, value);
  if (kind === 0) return long();
  if (kind === 1) return four(radius).join(' ');
  if (kind === 2) return four(radius).join(' ') + ' / ' + four(radius).join(' ');
  return ['50%', '30%', '12% 40%', '100% 20% 100% 20%'][Math.floor(next() * 4)];
}

function boxes(count, seed, border) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  return Array.from({ length: count }, (_, i) => ({
    size: [20 + Math.floor(next() * 28), 18 + Math.floor(next() * 26)],
    radius: corners(next, i % 4), background: pick(backgrounds.slice(border === null ? 1 : 0)), sides: border?.(next, pick) ?? [],
  }));
}

/** 네 변이 같은 테두리 */
const uniform = (next, pick) => Array(4).fill({ width: 1 + Math.floor(next() * 9), style: next() < 0.5 ? 'solid' : pick(shapes),
  color: pick(next() < 0.7 ? opaque : translucent) });
/** 변마다 너비와 색, 모양이 다른 테두리 */
const mixed = (next, pick) => Array.from({ length: 4 }, () => ({ width: 1 + Math.floor(next() * 9), style: next() < 0.6 ? 'solid' : pick(shapes),
  color: pick(next() < 0.8 ? opaque : translucent) }));

export const cornerSamples = () => [...boxes(200, 20270201, null), ...boxes(240, 20270202, uniform), ...boxes(200, 20270203, mixed)];

/** `border-radius`를 쓰는 여러 방법 */
const radii = ['border-radius:8px', 'border-radius:50%', 'border-radius:10px 24px', 'border-radius:4px 8px 12px 16px', 'border-radius:10px / 20px',
  'border-radius:50% / 10px', 'border-radius:calc(10% + 4px)', 'border-radius:1em', 'border-radius:min(20px, 30%)', 'border-radius:999px',
  'border-radius:0 16px 0 16px', 'border-radius:10% 40% 70% 90%', 'border-radius:8px;border-top-left-radius:0', 'border-top-right-radius:30px 12px',
  'border-start-start-radius:16px', 'border-end-start-radius:20px;direction:rtl', 'border-start-end-radius:14px;direction:rtl', 'border-radius:calc(4px - 10%)'];
const shells = ['width:100px;height:40px;background-color:#244878', 'width:60px;height:56px;background-color:#90dbc7;border:3px solid #244878',
  'width:101px;height:31px;border:1px solid #c9507a', 'width:80px;height:48px;border:6px double #244878;background-color:#ffe9a8',
  'width:90px;height:52px;border:solid #c9507a;border-width:2px 9px 5px 1px'];
/** 줄이 바뀌면 조각마다 끊긴 쪽이 각진다. 글자는 투명하게 두고 상자만 비교한다. */
const inlines = ['border-radius:8px', 'border-radius:50%', 'border-radius:999px', 'border-radius:4px 12px 0 8px', 'border-radius:30% / 6px'];
const marks = ['background-color:#244878;padding:2px 6px', 'border:2px solid #c9507a;padding:0 4px', 'background-color:#ffe9a8;border:3px solid #244878'];
const lines = ['XX <mark>XXX</mark>', '<mark>XX XXX XX</mark>', 'X <mark>XXXX XXXXX</mark> X'];

export const styleCell = [112, 88];
export const styleCards = [
  ...shells.flatMap(shell => radii.map(radius => '<section style="box-sizing:border-box;' + shell + ';' + radius + '"></section>')),
  ...['ltr', 'rtl'].flatMap(direction => inlines.flatMap(radius => marks.flatMap(mark => lines.map(line =>
    '<p dir="' + direction + '" style="width:112px">' + line.replace('<mark>', '<mark style="' + mark + ';' + radius + '">') + '</p>')))),
];
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0}p{margin:0;font-family:Ahem;font-size:16px;line-height:28px;color:transparent}mark{color:transparent}';

/** 입력을 받는 영역을 확인할 상자와, 모서리 둘레의 점 */
export function hitSamples() {
  const next = generator(20270204);
  const fraction = limit => Math.floor(next() * limit * 64) / 64;
  return Array.from({ length: 60 }, (_, i) => {
    const box = [2 + fraction(6), 2 + fraction(6), 20 + fraction(28), 18 + fraction(26)];
    const points = Array.from({ length: 60 }, () => {
      const at = axis => box[axis] + (next() < 0.5 ? next() * 16 - 2 : box[axis + 2] - next() * 16 + 2);
      return [at(0), at(1)].map(value => Math.round(value * 100) / 100);
    });
    return { box, radius: corners(next, i % 4), points };
  });
}

export const cornerCard = ({ size: [width, height], radius, background, sides }) => '<div style="box-sizing:border-box;width:' + width
  + 'px;height:' + height + 'px;border-radius:' + radius + ';background-color:' + background + (sides.length ? ';'
  + ['width', 'style', 'color'].map(key => 'border-' + key + ':' + sides.map(side => side[key] + (key === 'width' ? 'px' : '')).join(' ')).join(';') : '')
  + '"></div>';
