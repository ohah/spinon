import { generator } from './flex-tree-samples.mjs';

/** 문서를 여는 화면의 크기 */
export const viewport = [360, 400];
export const font = "font:10px/16px Ahem";

const list = values => values.filter(Boolean).join(';');

/** 화면의 왼쪽이나 위로 나간 상자와, 높이가 없는 `html` */
const edgePages = [
  ['width:500px', 'position:absolute;top:20px;width:50px;height:40px'],
  ['', 'position:absolute;top:500px;left:-100px;width:50px;height:300px'],
  ['', 'position:absolute;top:500px;left:-100px;width:100.4px;height:300px'],
  ['', 'position:absolute;top:-100px;left:500px;width:300px;height:50px'],
  ['height:100px', 'margin:0 0 0 -100px;width:50px;height:900px'],
].map(([html, style]) => ({ html, body: 'margin:0', content: '<p style="' + style + '"></p>' }));

/** 상자가 화면 밖으로 넘치는 방법을 섞은 문서. `html`과 `body`의 스타일, `body`의 내용을 차례로 담는다. */
export function pageSamples({ count = 300, seed = 20290701 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const size = values => next() < 0.5 && pick(values);
  const node = depth => {
    const kind = next();
    const own = list([
      next() < 0.4 && 'width:' + pick([30, 120, 300, 420, 610.5]) + 'px', next() < 0.45 && 'height:' + pick([12, 90, 260, 430.375, 700.6875]) + 'px',
      next() < 0.35 && 'margin:' + pick(['0 0 40px', '30px 0 0 200px', '-20px 0 0 -60px', '10px 50px 70px 10px', '0 0 25px', '0 0 -30px']), next() < 0.2 && 'padding:' + pick(['20px', '0 0 90px 30px']),
      next() < 0.2 && 'overflow:hidden', next() < 0.12 && 'border:7px solid',
      next() < 0.3 && pick(['position:relative;top:120px;left:80px', 'position:relative;top:-90px;left:-70px', 'position:absolute;top:380px;left:330px', 'position:absolute;right:-40px;bottom:-60px', 'position:absolute', 'position:fixed;top:390px;left:350px', 'position:relative']),
      next() < 0.12 && 'direction:rtl', next() < 0.15 && 'white-space:nowrap', next() < 0.1 && 'box-shadow:0 0 0 90px #000', next() < 0.1 && 'outline:50px solid',
    ]);
    if (depth > 2 || kind < 0.3) return '<p style="' + own + '">' + pick(['', 'XXXX', 'XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX', 'XX XXXXX XXX XXXX XXXXXX XX XXXXX XXXX XX', 'XX<b style="padding:0 30px;margin:0 20px">XX</b>', 'X<kbd style="width:' + pick([40, 390]) + 'px;height:' + pick([20, 420]) + 'px"></kbd>']) + '</p>';
    const isFlex = kind < 0.45;
    return '<section style="' + list([own, isFlex && 'display:flex']) + '">' + Array.from({ length: 1 + Math.floor(next() * 3) }, () => node(depth + 1)).join('') + '</section>';
  };
  const pages = Array.from({ length: count }, () => {
    const html = list([size(['overflow:hidden', 'height:100%', 'padding:0 0 30px', 'overflow-x:hidden', 'width:500px'])]) || '';
    // `html`에 `overflow`가 있으면 `body`의 것은 화면이 아니라 `body`를 스크롤 상자로 만든다.
    const clip = /overflow/.test(html) ? 'overflow:hidden' : 'overflow-x:hidden';
    return { html, body: list(['margin:' + pick(['0', '8px', '20px 0 60px']), size([clip, 'height:200px', 'padding:12px', 'position:relative', 'width:200px', 'overflow:hidden', 'height:100%'])]),
      content: Array.from({ length: 1 + Math.floor(next() * 3) }, () => node(0)).join('') };
  });
  return [...pages, ...edgePages];
}

/** 스크롤해서 픽셀과 입력을 비교할 문서. 화면은 `cell` 크기이고, 배율이 있는 화면에서도 정수 개의 픽셀이다. */
export const cell = [160, 120];
export const scale = 2.625;
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
export const scrollStyle = 'body,p,b,kbd,em{font:10px/16px Ahem}body{margin:0;color:#142a46}p{margin:0}section{position:relative}kbd{display:inline-block;background-color:#90dbc7}b{background-color:#ffe9a8}';

/** 문서와, 스크롤할 자리(CSS px)를 담은 조건 */
export function scrolledPages({ count = 60, seed = 20290702 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const fills = ['#ffe9a8', '#90dbc7', '#a9d18e', '#f4b183', '#bee3f8', '#244878'];
  const block = depth => {
    const own = list([
      'height:' + pick([12, 26, 43, 70]) + 'px', next() < 0.75 && 'background-color:' + pick(fills), next() < 0.4 && 'margin:' + pick(['6px 0', '0 0 9px 14px', '-5px 0 0 20px', '4px 30px 0 -8px']),
      next() < 0.25 && 'width:' + pick([60, 190, 260]) + 'px', next() < 0.25 && 'border-radius:' + pick(['7px', '50%']), next() < 0.2 && 'border:3px solid #c9507a', next() < 0.2 && 'overflow:hidden',
      next() < 0.15 && 'outline:2px solid #2f855a', next() < 0.15 && 'opacity:.6', next() < 0.15 && pick(['position:relative;z-index:1', 'position:relative;z-index:-1', 'position:relative;left:11px;top:7px']),
      next() < 0.12 && pick(['position:absolute;right:4px;bottom:9px;width:22px', 'position:absolute;left:150px;top:30px;width:40px']),
    ]);
    const content = pick(['', 'XX XXX', 'X<b>XX</b>X', 'X<kbd style="width:22px;height:9px"></kbd>X', '<em style="text-decoration:underline">XXX</em>']);
    // 위치를 정한 상자가 넘친 내용을 자르면 Chrome에서는 테두리 위에서도 안쪽 요소가 입력을 받는다. C13.1에서 다룬 차이다.
    return depth && next() < 0.3 ? '<section style="' + (own.includes('overflow') ? own.replace(/(^|;)border:[^;]+/, '') : own) + '">' + block(depth - 1) + block(depth - 1) + '</section>' : '<p style="' + own + '">' + content + '</p>';
  };
  const bars = ['', '', '<p style="position:fixed;left:0;top:0;width:160px;height:14px;background-color:#c9507a">XX</p>', '<section style="position:fixed;right:5px;bottom:6px;width:34px;height:22px;background-color:#142a46;overflow:hidden;border-radius:6px"><p style="margin:5px;height:30px;background-color:#ffe9a8"></p></section>',
    '<p style="position:fixed;left:20px;top:40px;width:50px;height:20px;background-color:rgb(36 72 120 / .5);z-index:2"></p>'];
  return Array.from({ length: count }, () => ({
    html: Array.from({ length: 3 + Math.floor(next() * 6) }, () => block(1)).join('') + pick(bars),
    scroll: [next() < 0.4 ? pick([3, 17, 1000]) : 0, pick([1, 13, 28, 47, 90, 1000])],
  }));
}

export const pageStyle = 'body,p,b,kbd{' + font + '}p{margin:0}kbd{display:inline-block}';
