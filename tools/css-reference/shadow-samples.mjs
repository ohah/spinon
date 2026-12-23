import { generator } from './flex-tree-samples.mjs';

export const cell = [120, 96];
/** 가로와 세로로 몇 픽셀마다 하나씩 읽을지. 그림자는 픽셀마다 색이 달라 모두 담으면 너무 크다. */
export const step = 3;

const shadow = style => '<div style="padding:24px"><section style="box-sizing:border-box;width:64px;height:44px;' + style + '"></section></div>';
const colors = ['#000000', '#c9507a', '#244878', 'rgb(0 0 0 / .3)', 'rgb(36 72 120 / .6)'];
const backgrounds = ['', 'background-color:#ffffff;', 'background-color:#90dbc7;', 'background-color:rgb(255 233 168 / .5);'];
const borders = ['', '', 'border:4px solid #244878;', 'border:solid #c9507a;border-width:2px 8px 5px 1px;', 'border:3px solid rgb(36 72 120 / .4);'];
const radii = ['', '', 'border-radius:12px;', 'border-radius:20px;', 'border-radius:24px 4px;', 'border-radius:0 18px 0 6px;', 'border-radius:30px / 12px;', 'border-radius:3px;'];

/** 길이와 색, 상자의 모양을 무작위로 섞은 그림자 */
function mixed(count, seed) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const whole = (low, high) => low + Math.floor(next() * (high - low + 1));
  const one = isInset => {
    const [x, y] = next() < 0.3 ? [0, 0] : [whole(-9, 9), whole(-9, 9)];
    const blur = next() < 0.25 ? 0 : whole(1, 24);
    const spread = next() < 0.4 ? 0 : whole(-8, 14);
    return x + 'px ' + y + 'px ' + blur + 'px ' + spread + 'px ' + pick(colors) + (isInset ? ' inset' : '');
  };
  return Array.from({ length: count }, (_, i) => {
    const list = Array.from({ length: next() < 0.7 ? 1 : 2 }, () => one(i % 5 < 2));
    return shadow(pick(backgrounds) + pick(borders) + pick(radii) + 'box-shadow:' + list.join(','));
  });
}

/** `box-shadow`를 쓰는 여러 방법 */
const styles = ['0 1px 3px rgb(0 0 0 / .3)', '0 0 0 3px #c9507a', '4px 4px', '4px 4px 0', '#244878 6px 6px 4px', 'inset 0 2px 6px #244878', '0 2px 6px inset #244878',
  '0 .5em 1em -.25em #000', '0 calc(2px + 4px) 8px #000', 'none', '0 0 #000', '0 0 0 0 #c9507a', '0 10px 15px -3px rgb(0 0 0 / .1), 0 4px 6px -4px rgb(0 0 0 / .1)',
  '0 0 0 2px #ffffff, 0 0 0 5px #244878', '0 0 12px transparent', '0 0 8px color-mix(in srgb, #c9507a 60%, transparent)', '0 0 8px hsl(200 80% 40% / .7)',
  '0 0 0 -40px #000', 'inset 0 0 0 40px #c9507a', 'inset 0 0 0 1px #244878, 0 3px 8px #000', '0 0 0 1.5px #244878', '1.5px 2.5px 0 #c9507a'];
const scenes = [
  // 뒤에 오는 형제의 그림자는 앞에 있는 상자 위에 그리고, 글자는 그 위에 놓인다.
  '<div style="padding:10px"><p style="background-color:#ffe9a8;color:#c9507a">XXXX XX</p><section style="height:30px;background-color:#ffffff;box-shadow:0 -4px 12px 4px #244878"></section></div>',
  // 자식의 그림자는 부모의 배경 위에 놓인다.
  '<div style="padding:16px;background-color:#90dbc7"><section style="padding:10px;background-color:#ffffff"><div style="height:24px;background-color:#ffe9a8;box-shadow:0 0 16px 4px #c9507a"></div></section></div>',
  // overflow가 자식의 그림자를 자르고, 자신의 그림자는 자르지 않는다.
  '<div style="padding:16px"><section style="overflow:hidden;height:56px;border-radius:20px;background-color:#ffffff;box-shadow:0 4px 12px #244878"><div style="margin:14px 14px 0;height:60px;background-color:#90dbc7;box-shadow:0 0 14px 6px #c9507a"></div></section></div>',
  '<div style="padding:16px"><section style="overflow:hidden;height:56px;background-color:#ffffff;box-shadow:0 0 0 3px #244878"><div style="margin:30px 60px 0 -8px;height:60px;box-shadow:0 0 14px 6px #c9507a"></div></section></div>',
  // 크기가 없는 상자도 번진 만큼 그림자를 그린다.
  '<div style="padding:40px"><section style="width:0;height:0;box-shadow:0 0 0 14px #c9507a"></section></div>',
  '<div style="padding:40px"><section style="width:0;height:0;border-radius:8px;box-shadow:0 0 10px 14px #244878"></section></div>',
  '<div style="padding:40px 20px"><section style="height:0;box-shadow:0 2px 6px 2px #000000"></section></div>',
  // 안쪽 그림자는 자식보다 아래에 놓인다.
  '<div style="padding:16px"><section style="height:56px;background-color:#ffe9a8;box-shadow:inset 0 0 14px 4px #c9507a"><p style="color:#244878">XX XX</p><div style="width:40px;height:20px;background-color:#90dbc7"></div></section></div>',
  '<div style="padding:16px"><section style="height:56px;visibility:hidden;background-color:#ffe9a8;box-shadow:0 0 14px 4px #c9507a"></section></div>',
];
const shells = ['background-color:#ffffff;', 'border:3px solid #244878;border-radius:10px;color:#c9507a;'];
export const shadowCards = [...mixed(200, 20270301), ...shells.flatMap(shell => styles.map(style => shadow(shell + 'box-shadow:' + style))), ...scenes];

export const styleSheet = 'body{margin:0}p{margin:0;font-family:Ahem;font-size:16px;line-height:20px}';
