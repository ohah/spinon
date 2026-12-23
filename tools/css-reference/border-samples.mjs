import { generator } from './flex-tree-samples.mjs';

export const cell = [30, 28];
/** `currentcolor`가 가리키는 색. 입체로 보이는 테두리에서는 쓰지 않는다. */
export const textColor = '#c9507a';

const colors = ['#ff0000', '#00ff00', '#0000ff', '#808080', '#244878', '#90dbc7', '#c9507a', '#000000', '#ffffff', '#1c1c1c',
  '#242424', '#300010', '#e8e8e8', '#eeeeee', '#fafad2', '#ff000080', '#0000ff40', '#00000099', 'transparent', 'currentcolor'];
const shapes = ['solid', 'inset', 'outset', 'groove', 'ridge', 'double', 'none'];
const backgrounds = ['transparent', 'transparent', '#ffe9a8', '#90dbc7'];

/** 네 변의 너비와 모양, 색을 아무렇게나 섞은 상자. `names`에 있는 모양만 쓴다. */
function mixed(count, seed, names) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  return Array.from({ length: count }, () => {
    const base = { width: 1 + Math.floor(next() * 8), style: pick(names), color: pick(colors) };
    return {
      size: [22 + Math.floor(next() * 7), 20 + Math.floor(next() * 7)],
      background: pick(backgrounds),
      sides: Array.from({ length: 4 }, () => ({
        width: next() < 0.4 ? base.width : Math.floor(next() * 10),
        style: next() < 0.5 ? base.style : pick(names),
        color: next() < 0.5 ? base.color : pick(colors),
      })),
    };
  });
}

/** 네 변이 같은 상자. 모양마다 너비와 색을 모두 짝짓는다. */
const uniform = () => shapes.slice(0, -1).flatMap(style => [1, 2, 3, 4, 5, 6, 7, 8, 9].flatMap(width =>
  [colors[width], colors[(width * 5 + 2) % colors.length]].map(color => ({
    size: [28, 26], background: 'transparent', sides: Array.from({ length: 4 }, () => ({ width, style, color })),
  }))));

/** 크기가 0인 상자의 테두리로 만드는 삼각형 */
const triangles = () => [[8, 8, 8, 8], [0, 12, 20, 12], [13, 0, 13, 22], [5, 14, 21, 9]].flatMap(widths =>
  [0, 1, 2, 3].map(shown => ({
    size: [widths[1] + widths[3], widths[0] + widths[2]], background: 'transparent',
    sides: widths.map((width, i) => ({ width, style: 'solid', color: i === shown ? '#c9507a' : 'transparent' })),
  })));

export const borderSamples = () => [
  ...mixed(500, 20270125, ['solid', 'solid', 'solid', 'none']), ...triangles(), ...uniform(), ...mixed(500, 20270126, shapes),
];

/** 배율마다 픽셀 수를 잴 테두리의 너비 */
export const borderWidths = ['.01px', '.3px', '.38px', '.39px', '.5px', '.76px', '.77px', '1px', '1.14px', '1.15px', '1.5px', '1.9999px',
  '2px', '2.3px', '3px', '3.5px', '4px', '5.7px', '12px', '12.2px', '40px', 'thin', 'medium', 'thick', '.1em', 'calc(1px + .1em)'];
export const borderScales = [2.625, 3, 2];

/** 끝이 픽셀 사이에 놓이는 상자. 1/64px 단위의 좌표와, 배율 2.625에서 반 픽셀이 되는 좌표를 섞는다. */
export function edgeBoxes() {
  const next = generator(20270127);
  const at = limit => next() < 0.5 ? Math.floor(next() * limit) : Math.floor(next() * limit * 64) / 64;
  return Array.from({ length: 144 }, () => [at(14), at(14), 1 + at(20), 1 + at(20)]);
}

/** 칸 안에 놓을 요소 */
export const borderCard = ({ size: [width, height], background, sides }) => '<div style="box-sizing:border-box;width:' + width
  + 'px;height:' + height + 'px;color:' + textColor + ';background-color:' + background + ';'
  + ['width', 'style', 'color'].map(key => 'border-' + key + ':'
    + sides.map(side => side[key] + (key === 'width' ? 'px' : '')).join(' ')).join(';') + '"></div>';
