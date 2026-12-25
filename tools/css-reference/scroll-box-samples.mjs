import { generator } from './flex-tree-samples.mjs';

/** 문서를 여는 화면의 크기 */
export const viewport = [360, 400];
/** Android 에뮬레이터의 배율 */
export const scale = 2.625;
export const extentStyle = 'body,p,b,kbd{font:10px/16px Ahem}body,p,ul{margin:0;padding:0}ul{list-style:none}kbd{display:inline-block}';

const list = values => values.filter(Boolean).join(';');

/** 내용이 차지한 자리를 정하는 규칙을 하나씩 담은 상자. 스타일과 내용을 차례로 놓는다. */
const ruleBoxes = [
  // 블록과 섞인 글이 넘치면 안쪽 여백을 더하지 않는다. 블록이 없으면 더한다.
  ...['', '<div></div>'].map(block => ['width:150px;height:80px;padding:0 30px 0 0', 'X<kbd style="width:210px;height:20px"></kbd>' + block]),
  ['width:100px;height:40px;padding:0 0 12px', '<p>XX<kbd style="width:30px;height:60px;margin:0 0 20px"></kbd></p><p>X</p>'],
  // 상자보다 큰 음수 여백과, 볼 수 없는 쪽의 음수 여백
  ['width:100px;height:40px;padding:0 0 20px', '<p style="height:12px;margin:50px 0 -30px"></p>'], ['width:60px;height:40px;display:flex;padding:0 20px 0 0', '<p style="flex:none;width:12px;height:9px;margin:0 -30px 0 70px"></p>'], ['width:100px;height:40px', '<p style="height:30px;margin:0 -90px 0 60px;width:80px"></p>'],
  ['width:100px;height:40px;direction:rtl;padding:0 0 0 10px', '<p style="height:30px;margin:0 -30px 0 0;width:180px"></p>'], ['width:100px;height:40px;direction:rtl', '<p style="height:30px;margin:0 0 0 -200px;width:120px"></p>'],
  ['width:100px;height:40px;display:flex;flex-direction:column-reverse', '<p style="flex:none;height:90px;margin:-20px 0 -10px"></p>'],
  // 마지막 자식의 아래 여백은 부모의 것과 합쳐진다. 테두리나 뒤에 놓인 글이 있으면 합쳐지지 않는다.
  ...['', 'margin:0 0 20px', 'border-bottom:3px solid', 'overflow:hidden', 'height:50px'].map(own => ['width:100px;height:40px', '<div style="' + own + '"><p style="height:70px;margin:0 0 40px"></p></div>']),
  ['width:100px;height:40px', '<div style="margin:0 0 20px"><p style="height:70px;margin:0 0 -30px"></p></div>'], ['width:100px;height:40px', '<div><p style="height:70px;margin:0 0 40px"></p>X</div>'], ['width:100px;height:40px;display:flex', '<div><p style="height:70px;margin:0 0 40px"></p></div>'],
  // 여백만 있는 빈 블록
  ...['', '<p style="height:30px;margin:0 0 9px"></p>'].flatMap(before => ['margin:14px 0 9px', 'margin:0 0 50px'].map(own => ['width:100px;height:40px', before + '<div style="' + own + '"></div>'])),
  // 넓이가 없는 내용
  ...['auto', '30px'].map(height => ['width:100px;height:' + height + ';display:grid;grid-template-columns:80px 90px', '']), ['width:100px;height:auto', '<p style="height:0;width:200px"></p>'], ['width:100px;height:0', '<p style="height:20px;width:200px"></p>'],
].map(([style, content]) => '<ul style="overflow:auto;' + style + '">' + content + '</ul>');

/** 스크롤 상자와 그 안에 놓은 내용. `ul`이 스크롤 상자다. */
export function scrollBoxes({ count = 400, seed = 20291226 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, values) => next() < chance && pick(values);
  const text = () => pick(['', 'XXXX', 'XXXXXXXXXXXXXXXXXXXXXXXX', 'XX XXXXX XXX XXXX XXXXXX XX', 'XX<b style="padding:0 30px;margin:0 20px">XX</b>', 'X<kbd style="width:' + pick([40, 210]) + 'px;height:' + pick([20, 150]) + 'px"></kbd>', 'XX<b style="margin-right:90px">XXXXXXXX</b>']);
  const leaf = () => '<p style="' + list([
    maybe(0.5, ['width:30px', 'width:120px', 'width:260.4px', 'width:100%', 'width:140%', 'min-width:300px']), maybe(0.55, ['height:12px', 'height:90px', 'height:210.375px', 'height:100%', 'height:0']),
    maybe(0.45, ['margin:0 0 40px', 'margin:30px 0 0 60px', 'margin:-20px 0 0 -30px', 'margin:10px 50px 30px 10px', 'margin:0 25.25px 0 0', 'margin:0 0 -30px', 'margin:0 auto']), maybe(0.15, ['padding:20px', 'padding:0 0 60px 30px']),
    maybe(0.12, ['border:7px solid']), maybe(0.25, ['position:relative;top:60px;left:40px', 'position:relative;top:-70px;left:-50px', 'position:absolute;top:150px;left:140px', 'position:absolute;right:-40px;bottom:-60px', 'position:absolute', 'position:absolute;top:-90px;left:20px', 'position:fixed;top:300px']),
    maybe(0.12, ['white-space:nowrap']), maybe(0.06, ['flex:none', 'flex:1']), maybe(0.05, ['display:none', 'visibility:hidden', 'outline:50px solid', 'box-shadow:0 0 0 90px #000']),
  ]) + '">' + text() + '</p>';
  const inside = depth => Array.from({ length: pick([0, 1, 1, 2, 2, 3]) }, () => {
    const kind = next();
    if (depth && kind < 0.14) return box(depth - 1);
    if (depth && kind < 0.34) return '<div style="' + list([maybe(0.4, ['width:180px', 'height:70px', 'height:150%']), maybe(0.3, ['margin:0 0 20px', 'margin:9px 14px']), maybe(0.3, ['padding:6px 12px 18px']), maybe(0.25, ['display:flex', 'display:grid', 'position:relative', 'overflow:hidden'])]) + '">' + inside(depth - 1) + '</div>';
    return kind < 0.4 ? text() : leaf();
  }).join('');
  const box = depth => '<ul style="' + list([
    'overflow:' + pick(['auto', 'auto', 'auto', 'scroll', 'auto hidden', 'hidden auto', 'hidden']), 'width:' + pick(['100px', '150px', '97.25px', 'auto']), 'height:' + pick(['80px', '120px', '60.5px', 'auto']), maybe(0.4, ['padding:10px', 'padding:4px 12px 25px 7px', 'padding:0 30px 0 0', 'padding:0 0 9.25px']),
    maybe(0.3, ['border:3px solid', 'border:solid;border-width:1px 5px 9px 2px']), maybe(0.35, ['margin:12px 5px', 'margin:0.4px 0 0 0.7px']), maybe(0.35, ['position:relative']), maybe(0.3, ['display:flex', 'display:flex;flex-direction:column', 'display:flex;flex-wrap:wrap', 'display:grid', 'display:grid;grid-template-columns:80px 90px;gap:8px', 'display:inline-block']),
    maybe(0.1, ['white-space:nowrap', 'text-align:right', 'max-height:70px', 'box-sizing:border-box']), maybe(0.1, ['justify-content:center', 'align-items:end', 'align-items:center']), maybe(0.14, ['direction:rtl', 'direction:rtl', 'direction:ltr;display:flex;flex-direction:row-reverse', 'direction:ltr;display:flex;flex-direction:column-reverse', 'direction:ltr;display:flex;flex-wrap:wrap-reverse', 'direction:ltr;display:flex;flex-flow:column wrap-reverse']),
  ]) + '">' + inside(depth) + '</ul>';
  return [...Array.from({ length: count }, () => box(2)), ...ruleBoxes];
}

/** 스크롤해서 픽셀과 입력을 비교할 화면의 크기. 배율이 있는 화면에서도 정수 개의 픽셀이다. */
export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
export const scrolledStyle = 'body,p,b,kbd,em{font:10px/16px Ahem}body{margin:0;color:#142a46}p,ul{margin:0;padding:0}ul{list-style:none}kbd{display:inline-block;background-color:#90dbc7}b{background-color:#ffe9a8}';

/** 줄임표로 줄인 글과 둥근 모서리, 바깥을 기준으로 놓은 요소를 하나씩 담은 화면 */
const rulePages = [
  ...[10, 30, 1000].map(x => ['<ul style="overflow-x:auto;width:80px;height:32px;background-color:#ffe9a8;white-space:nowrap;text-overflow:ellipsis">X XXX XX XXXX X</ul>', [x, 0]]),
  // 스크롤 상자의 둥근 모서리는 제자리에 있고, 내용의 둥근 모서리는 함께 움직인다.
  ...[0, 19, 1000].map(y => ['<ul style="overflow:auto;width:96px;height:64px;border-radius:20px;background-color:#bee3f8"><li style="overflow:hidden;height:40px;margin:8px;border-radius:16px;background-color:#ffe9a8"><p style="height:60px;background-color:#90dbc7"></p></li><li style="height:48px;background-color:#c9507a"></li></ul>', [0, y]]),
  // 상자 밖을 기준으로 놓은 요소는 함께 움직이지 않고 잘리지 않는다.
  ...[0, 23].map(y => ['<ul style="overflow:auto;width:96px;height:48px;background-color:#bee3f8"><li style="height:90px;background-color:#ffe9a8"><p style="position:absolute;left:80px;top:32px;width:40px;height:40px;background-color:#c9507a"></p></li></ul>', [0, y]]),
].map(([html, at]) => ({ html, scroll: [0, 0], boxes: [at] }));

/** 스크롤 상자가 있는 문서와, 문서와 상자마다 스크롤할 자리(CSS px) */
export function scrolledBoxes({ count = 90, seed = 20291227 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, values) => next() < chance && pick(values);
  const fills = ['#ffe9a8', '#90dbc7', '#a9d18e', '#f4b183', '#bee3f8', '#244878'];
  const paint = () => [maybe(0.75, fills.map(fill => 'background-color:' + fill)), maybe(0.25, ['border-radius:7px', 'border-radius:50%', 'border-radius:0 14px 14px 0']), maybe(0.12, ['outline:2px solid #2f855a']), maybe(0.12, ['opacity:.6'])];
  const leaf = () => '<p style="' + list([
    'height:' + pick([12, 26, 43, 70]) + 'px', ...paint(), maybe(0.35, ['margin:6px 0', 'margin:0 0 9px 14px', 'margin:-5px 0 0 20px', 'margin:4px 30px 0 -8px']), maybe(0.35, ['width:60px', 'width:190px', 'width:260px']), maybe(0.15, ['border:3px solid #c9507a']),
    maybe(0.12, ['overflow:hidden']), maybe(0.22, ['position:relative;z-index:1', 'position:relative;z-index:-1', 'position:relative;left:11px;top:7px', 'position:absolute;right:4px;bottom:9px;width:22px', 'position:absolute;left:110px;top:60px;width:40px', 'position:fixed;left:20px;top:40px;width:50px;height:20px']),
    maybe(0.1, ['box-shadow:3px 4px 5px #244878', 'box-shadow:inset 0 0 0 3px #2f855a']),
  ]) + '">' + pick(['', 'XX XXX', 'X<b>XX</b>X', 'X<kbd style="width:22px;height:9px"></kbd>X', '<em style="text-decoration:underline">XXX</em>']) + '</p>';
  const inside = depth => Array.from({ length: pick([2, 3, 4]) }, () => depth && next() < 0.3 ? box(depth - 1) : next() < 0.12 ? pick(['XX XXXX', 'XXXXXXXXXXXXXXXXXXXX']) : leaf()).join('');
  // 위치나 불투명도를 정한 상자의 테두리에서는 Chrome이 안쪽 요소에 입력을 준다. C13.1에서 다룬 차이다. 배경 없이 둥근 상자의
  // 그림자는 곡선의 색이 조금 다르다.
  const settle = style => (/position|opacity/.test(style) ? style.replace(/;border:[^;]+(;border-width:[^;]+)?/, '') : style).replace(/(border-radius:50%.*);box-shadow.*$/, '$1');
  const box = depth => '<ul style="' + settle(list([
    'overflow:' + pick(['auto', 'auto', 'auto', 'scroll', 'auto hidden', 'hidden auto']), 'width:' + pick([72, 104, 128, 144]) + 'px', 'height:' + pick([48, 64, 80, 96]) + 'px', ...paint(), maybe(0.35, ['padding:5px', 'padding:0 9px 14px 3px']),
    maybe(0.25, ['border:2px solid #142a46', 'border:solid #142a46;border-width:1px 5px 3px 2px']), maybe(0.3, ['margin:5px 8px', 'margin:0 0 7px 16px']), maybe(0.25, ['position:relative', 'position:relative;z-index:1']), maybe(0.2, ['display:flex', 'display:flex;flex-direction:column', 'display:grid;grid-template-columns:60px 90px;gap:4px']),
    maybe(0.08, ['white-space:nowrap', 'text-align:right']), maybe(0.12, ['direction:rtl', 'direction:ltr;display:flex;flex-direction:row-reverse', 'direction:ltr;display:flex;flex-direction:column-reverse']), maybe(0.08, ['box-shadow:2px 3px 0 #c9507a']),
  ])) + '">' + inside(depth) + '</ul>';
  const pages = Array.from({ length: count }, () => {
    const html = Array.from({ length: pick([1, 1, 2]) }, () => maybe(0.3, ['<p style="height:24px;background-color:#bee3f8">XX</p>', 'XXXX']) || '').join('') + box(1) + (next() < 0.35 ? leaf() + box(0) : '');
    const boxes = (html.match(/<ul/g) || []).map(() => [next() < 0.6 ? pick([3, 17, 41, 1000, -9, -1000]) : 0, next() < 0.85 ? pick([1, 13, 28, 47, 1000, -23]) : 0]);
    return { html, scroll: [0, next() < 0.4 ? pick([5, 23, 1000]) : 0], boxes };
  });
  return [...pages, ...rulePages];
}
