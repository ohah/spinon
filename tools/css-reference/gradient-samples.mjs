import { generator } from './flex-tree-samples.mjs';

/** 카드의 크기. 배율이 있는 화면에서도 정수 개의 픽셀이다. */
export const cell = [120, 80];
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
export const cardStyle = 'body{margin:0}section,p{margin:0;color:#142a46;font:10px/16px Ahem}b{font-weight:400}';

const colors = ['#244878', '#90dbc7', '#ffe9a8', '#c9507a', '#000', '#fff', 'rgb(201 80 122 / .4)', 'transparent', 'rgb(36 72 120 / 0)', 'currentcolor', '#f4b183'];
const list = values => values.filter(Boolean).join(';');

/** 모양과 색의 자리를 섞은 그러데이션 하나 */
function gradient(next) {
  const pick = values => values[Math.floor(next() * values.length)];
  const kind = pick(['linear', 'linear', 'radial', 'conic']);
  const isRepeating = next() < 0.25;
  const [lengths, unit] = kind === 'conic' ? [['0deg', '40deg', '10%', '120deg', '55%', '.6turn', '90%', '300deg'], '%'] : [['0', '6px', '10%', '20px', '33%', '47px', '60%', 'calc(100% - 9px)', '83%', '110%', '-13%', 'calc(20% + 3px)'], ''];
  const count = pick([2, 2, 2, 3, 3, 4, 5]);
  const stops = [];
  for (let i = 0; i < count; ++i) {
    // 자리가 뒤바뀌거나 겹친 색도 섞는다.
    const at = next() < 0.45 ? ' ' + pick(lengths) + (next() < 0.2 ? ' ' + pick(lengths) : '') : '';
    stops.push(pick(colors) + at);
    if (i + 1 < count && next() < 0.12) stops.push(pick(lengths.filter(length => !/-/.test(length))));
  }
  // 원뿔의 이음매나 원의 경계가 픽셀의 가운데를 지나면 Chrome에서도 계산의 오차가 색을 정한다. 중심을 조금 옮겨 피한다.
  const place = () => 'at ' + pick(['calc(50% + .3px) calc(50% - .2px)', 'calc(50% - .15px) calc(50% + .35px)', '.3px calc(50% + .2px)', 'right 20.3px top 10.2px', '30.3% 70.2%', '.2px .3px', '130.3% 20.1%', '15.2px bottom']);
  const head = {
    linear: () => pick(['', '', 'to right', 'to left', 'to top', 'to bottom right', 'to top left', 'to left bottom', '45deg', '90deg', '-30deg', '200deg', '.4turn', '117.5deg']),
    radial: () => [pick(['', '', 'circle', 'closest-side', 'circle farthest-side', 'ellipse closest-corner', 'circle closest-corner', '30px', '40px 18px', '50% 25%', '9px 60px']), place()].filter(Boolean).join(' '),
    conic: () => [pick(['', '', 'from 45deg', 'from -.2turn', 'from 200deg']), place()].filter(Boolean).join(' '),
  }[kind]();
  return (isRepeating ? 'repeating-' : '') + kind + '-gradient(' + [head, ...stops].filter(Boolean).join(', ') + ')';
}

/** 놓을 자리와 크기, 되풀이하는 방법을 섞은 배경 한 층 */
function layer(next) {
  const pick = values => values[Math.floor(next() * values.length)];
  return {
    image: gradient(next),
    position: next() < 0.5 ? '' : pick(['0 0', '7px 5px', '50% 50%', 'right 6px bottom', '-9px 4px', '100% 0', '30% 80%', 'calc(50% + 3px) 2px']),
    size: next() < 0.35 ? '' : pick(['20px 16px', '50% 50%', '12px', 'auto 10px', '30% 100%', '100% 8px', '8px 8px', 'cover', 'contain', '25px 7px', '17.5px 9.25px', '140% 60%']),
    repeat: next() < 0.45 ? '' : pick(['no-repeat', 'repeat-x', 'repeat-y', 'space', 'round', 'round space', 'no-repeat repeat', 'space no-repeat']),
    box: next() < 0.6 ? '' : pick(['border-box', 'padding-box', 'content-box', 'padding-box border-box', 'content-box border-box', 'border-box content-box']),
  };
}

const layerText = ({ image, position, size, repeat, box }) => [image, size ? (position || '0 0') + ' / ' + size : position, repeat, box].filter(Boolean).join(' ');

/** 그러데이션의 모양과, 배경을 놓는 방법을 섞은 카드 */
export function gradientCards({ seed = 20290801 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const shapes = Array.from({ length: 240 }, () => '<section style="' + list([
    'width:' + pick([120, 97, 64, 33, 110.5]) + 'px', 'height:' + pick([80, 61, 40, 17, 52.25]) + 'px', next() < 0.2 && 'margin:' + pick(['3px 0 0 5px', '1.5px 0 0 2.25px']),
    next() < 0.3 && 'background-color:' + pick(['#a9d18e', '#bee3f8']), 'background-image:' + gradient(next)]) + '"></section>');
  const places = Array.from({ length: 240 }, () => {
    const radius = next() < 0.3 && 'border-radius:' + pick(['8px', '50%', '20px 3px', '14px / 6px']);
    // 둥근 상자에서 안쪽 여백 없이 안쪽 상자로 자르면 Chrome은 곡선을 두 번 섞는다. 보이지 않을 만큼 작은 차이라서 뺀다.
    const layers = Array.from({ length: pick([1, 1, 1, 2, 3]) }, () => layer(next)).map(item => radius ? { ...item, box: '' } : item).map(layerText);
    if (next() < 0.35) layers[layers.length - 1] += ' ' + pick(['#a9d18e', 'rgb(190 227 248 / .6)']);
    return '<section style="' + list(['width:' + pick([90, 71, 48, 60.5]) + 'px', 'height:' + pick([52, 41, 28, 33.25]) + 'px', next() < 0.2 && 'margin:' + pick(['3px 0 0 5px', '1.5px 0 0 2.25px']),
      next() < 0.4 && 'border:' + pick(['4px solid rgb(36 72 120 / .5)', '3px solid transparent', '6px double #c9507a', '2px dashed #142a46']), next() < 0.35 && 'padding:' + pick(['5px', '3px 9px 0 4px', '2.5px']),
      radius, 'background:' + layers.join(', ')]) + '"></section>';
  });
  return [shapes, places];
}

/** 문서를 여는 화면의 크기. 배율이 있는 화면에서도 정수 개의 픽셀이다. */
export const pageCell = [160, 120];

/** 높이가 없거나 보이지 않거나, 블록이 아닌 `html` */
const rarePages = [
  ['display:flex;visibility:hidden', 'background:linear-gradient(#244878, #90dbc7) 0 0 / 20px 20px', '<p style="height:9px"></p>', 0],
  ['display:flex', 'background:radial-gradient(#c9507a, #ffe9a8) 3px 5px / 30px 20px', '', 0],
  ['', 'background:linear-gradient(90deg, #244878, #90dbc7) 0 0 / 50px 20px', '', 0],
  ['border:5px solid #c9507a', 'background:linear-gradient(#244878, #ffe9a8) 0 3px / 30px 8px round', '', 0],
  ['display:grid;opacity:.5', 'width:60px;background:linear-gradient(#244878 50%, transparent 0) 0 0 / 16px 16px', '<p style="height:200px"></p>', 30],
].map(([root, body, html, down]) => ({ root, body, html, scroll: [0, down] }));

/** 페이지로 번지는 `html`과 `body`의 배경을 섞은 문서와, 스크롤할 자리(CSS px) */
export function gradientPages({ seed = 20290802, count = 80 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (share, values) => next() < share && pick(values);
  const background = () => 'background:' + Array.from({ length: pick([1, 1, 2]) }, () => layerText(layer(next))).join(', ') + (next() < 0.3 ? ' ' + pick(['#a9d18e', 'rgb(190 227 248 / .6)']) : '');
  const block = () => '<p style="' + list(['height:' + pick([9, 26, 43, 90]) + 'px', some(0.4, ['background-color:#ffe9a8', 'background-color:rgb(36 72 120 / .3)', 'background:linear-gradient(90deg, #f4b183, #90dbc7)']), some(0.4, ['margin:6px 0', 'margin:0 0 9px 14px', 'margin:-5px 0 0 20px']),
    some(0.25, ['width:60px', 'width:230px']), some(0.12, ['position:relative;z-index:-1', 'opacity:.5'])]) + '"></p>';
  const bars = ['', '', '', '<p style="position:fixed;left:0;top:0;width:160px;height:14px;background:linear-gradient(90deg, #c9507a, transparent)"></p>'];
  const pages = Array.from({ length: count }, () => ({
    root: list([some(0.35, ['height:100%', 'height:50px', 'height:40.25px', 'width:90px', 'width:130.5px']), some(0.2, ['padding:7px 3px', 'padding:2.5px']), some(0.2, ['border:5px solid #c9507a', 'border:3px dashed #142a46;border-radius:20px']),
      some(0.15, ['opacity:.6', 'visibility:hidden']), next() < 0.12 && 'background-color:#bee3f8', next() < 0.25 && background()]) || '',
    body: list([some(0.4, ['margin:8px', 'margin:20px 5px 0', 'margin:0 0 12px 1.5px']), some(0.2, ['padding:5px', 'height:100%', 'min-height:120px']), some(0.15, ['border:4px solid rgb(36 72 120 / .5)', 'border-radius:16px']),
      some(0.12, ['opacity:.5', 'visibility:hidden', 'position:relative;z-index:-1']), next() < 0.85 && background()]) || '',
    html: Array.from({ length: Math.floor(next() * 5) }, block).join('') + pick(bars),
    scroll: [next() < 0.25 ? pick([3, 17, 1000]) : 0, pick([0, 0, 1, 28, 47, 1000])],
  }));
  return [...rarePages, ...pages];
}

/** 여러 줄에 걸치거나 겹친 인라인 요소에 그러데이션을 놓은 문단 */
export function gradientInlines({ seed = 20290803, count = 120 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (share, values) => next() < share && pick(values);
  const words = () => pick(['XXXX', 'XX XXX', 'XXXX XXXX XX', 'X XXXX XXXXXXX XXX XX', 'XXXXXXXXXXX XXXX', '']);
  const mark = depth => {
    const radius = some(0.25, ['border-radius:8px', 'border-radius:50%']);
    const layers = Array.from({ length: pick([1, 1, 2]) }, () => layerText(next() < 0.15 ? { image: 'linear-gradient(transparent 60%, #ffe9a8 60%)' } : layer(next)));
    if (next() < 0.3) layers[layers.length - 1] += ' ' + pick(['#a9d18e', 'rgb(190 227 248 / .6)']);
    const style = list(['background:' + layers.join(', '), some(0.5, ['padding:3px 7px', 'padding:0 4px', 'padding:2.5px 0 1px 9px']), some(0.35, ['border:3px solid rgb(201 80 122 / .5)', 'border:2px solid transparent', radius ? '' : 'border-left:4px solid #142a46']), some(0.2, ['margin:0 5px', 'margin-left:-4px']), radius]);
    return '<b style="' + style + '">' + words() + (depth && next() < 0.35 ? mark(depth - 1) : '') + words() + '</b>';
  };
  return Array.from({ length: count }, () => '<p style="' + list(['width:' + pick([120, 118.5, 90]) + 'px', 'line-height:' + pick([16, 20, 25]) + 'px', 'color:' + pick(['transparent', 'transparent', '#142a46']), some(0.25, ['direction:rtl', 'text-align:center']), some(0.2, ['margin:3px 0 0 1.5px', 'overflow:hidden;height:33px;border-radius:12px'])])
    + '">' + words() + mark(1) + words() + '</p>');
}

/** 자주 쓰는 방법 */
const uses = [
  'width:120px;height:70px;background:radial-gradient(#244878 1px, transparent 1px) 0 0 / 10px 10px #edf2f7',
  'width:113px;height:67px;background:radial-gradient(circle, #c9507a 2.5px, transparent 3px) 5px 4px / 12px 12px',
  'width:120px;height:70px;background:linear-gradient(#b8c4d2 1px, transparent 1px) 0 0 / 16px 16px, linear-gradient(90deg, #b8c4d2 1px, transparent 1px) 0 0 / 16px 16px',
  'width:120px;height:70px;background:repeating-conic-gradient(#b8c4d2 0 25%, #fff 0 50%) 0 0 / 24px 24px',
  'width:110px;height:60px;background:repeating-linear-gradient(-45deg, #ffe9a8 0 6px, #f4b183 0 12px)',
  'width:110px;height:60px;border:3px solid transparent;border-radius:14px;background:linear-gradient(#fff, #fff) padding-box, linear-gradient(45deg, #244878, #c9507a) border-box',
  'width:112px;height:16px;border-radius:8px;background:linear-gradient(90deg, #2f855a 63%, #edf2f7 0)',
  'width:120px;height:18px;border-radius:4px;background:linear-gradient(100deg, #edf2f7 40%, #fff 50%, #edf2f7 60%) 60% 0 / 200% 100%',
  'width:64px;height:64px;border-radius:50%;background:conic-gradient(#244878 35%, #90dbc7 0 80%, #edf2f7 0)',
  'width:64px;height:64px;border-radius:50%;background:radial-gradient(farthest-side, #fff 70%, transparent 72%), conic-gradient(from -90deg, #c9507a, #f4b183 270deg, #edf2f7 0)',
  'width:120px;height:80px;background:linear-gradient(in oklch, #c9507a, #244878)', 'width:120px;height:80px;background:linear-gradient(90deg in hsl longer hue, #c9507a, #90dbc7)',
  'width:120px;height:80px;background:linear-gradient(90deg in hsl increasing hue, #c9507a, 30%, #90dbc7)', 'width:120px;height:80px;background:linear-gradient(in oklab to right, transparent, #244878)', 'width:120px;height:80px;background:linear-gradient(in srgb-linear 90deg, #000, #fff)',
  'width:120px;height:80px;background:conic-gradient(in hwb shorter hue, #c9507a, #90dbc7 30%, #c9507a)', 'width:120px;height:80px;background:radial-gradient(in lab circle, #ffe9a8, 30%, #244878)',
  '--brand:#c9507a;color:#2f855a;width:120px;height:80px;background:linear-gradient(to left top, var(--brand), currentcolor 70%)',
  'font-size:12px;width:9em;height:5rem;background:linear-gradient(#ffe9a8 1.5em, #244878 0 2rem, #90dbc7 0) 0 0 / 100% 3em',
  'width:118px;height:70px;padding:4px;border:2px solid #142a46;background-image:linear-gradient(90deg, #ffe9a8, #c9507a), linear-gradient(#90dbc7, #244878), linear-gradient(45deg, #fff, #000);background-size:30px 20px, 50% 50%;background-repeat:no-repeat, repeat-x;background-position:right bottom, 0 0;background-origin:content-box',
  'width:120px;height:80px;background-image:none, linear-gradient(90deg, #ffe9a8, #c9507a);background-size:10px 10px, 40px 100%',
  'width:120px;height:80px;background:linear-gradient(#244878)', 'width:120px;height:80px;background:linear-gradient(90deg, #ffe9a8 20% 80%)',
];

/** 무작위 카드에서는 드문 자리와 크기 */
const edges = [
  ...['#000, #fff', '#000, #fff 50%', '#000 10%, #fff', '#000, #fff 7px', '#000, 47px, #fff', '#fff, #90dbc7, #c9507a calc(100% - 9px)', 'rgb(201 80 122 / .4), #000 20%, #ffe9a8'].flatMap(stops => ['closest-side at 15.2px bottom', '30px 0px', 'circle 0px'].map(shape => 'width:40px;height:30px;background:repeating-radial-gradient(' + shape + ', ' + stops + ')')),
  'width:64px;height:40px;background:radial-gradient(0px 30px, #000, #90dbc7)', 'width:64px;height:40px;background:radial-gradient(circle 20px, #000 110%, #0f0)',
  ...['#000 101%, #0f0 101%', '#000 110%, transparent', '#0f0 -4%, #000 -4%'].flatMap(stops => ['', 'to top, '].map(to => 'width:58px;height:51px;background:linear-gradient(' + to + stops + ') 100% 0 / 20px 16px space')),
  'width:58px;height:51px;background:repeating-linear-gradient(to top, #000, #0f0) 100% 0 / 20px 16px space', 'width:58px;height:51px;background:repeating-linear-gradient(to left, #f4b183, #000 50%) 0 0 / 16px 20px space',
  'width:103px;height:31px;background:linear-gradient(#000, #c9507a) 50% 50% / 20.25px 9.25px space', 'width:97px;height:70px;background:radial-gradient(#ffe9a8, #244878) 0 0 / 11.4px 12.7px space',
  'width:90px;height:33px;background:linear-gradient(90deg, #000, #fff) 0 0 / 12px round space', 'width:90px;height:33px;background:linear-gradient(#000, #fff) 0 0 / auto 12px space round', 'width:61px;height:41px;background:radial-gradient(#000, #fff) 0 0 / 14px auto round repeat',
  'width:60.5px;height:31px;background:linear-gradient(90deg, #000, #888) 50% 50% / 8px 8px round space', 'width:90px;height:41px;background:linear-gradient(#000, #888) 30% 80% / 140% 60% round',
];

/** 줄 안에 놓인 요소. 글자가 투명하면 배경만 보인다. */
const lines = [
  ['color:transparent;line-height:22px', 'border-radius:50%;background:linear-gradient(90deg, #244878, #ffe9a8) padding-box', 'XXXX XXXX XXXX XX'],
  ['color:transparent;line-height:22px', 'border-radius:50%;padding:3px 7px;background:linear-gradient(90deg, #244878, #ffe9a8) content-box', 'XXXX XXXX XXXX XX'],
  ['color:transparent;line-height:22px;direction:rtl', 'border-radius:14px;border:3px solid transparent;background:linear-gradient(90deg, #244878, #ffe9a8) padding-box #90dbc7', 'XXXX XXXX XXXX XX'],
  ['line-height:17.4px;padding-top:.4px', 'background:linear-gradient(#ffe9a8, #ffe9a8)', 'XXX'],
];

export const gradientUses = [...[...uses, ...edges].map(style => '<section style="' + style + '"></section>'), ...lines.map(([block, inline, text]) => '<p style="width:118px;' + block + '">XX<b style="' + inline + '">' + text + '</b>X</p>')];
