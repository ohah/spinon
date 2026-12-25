import { generator } from './flex-tree-samples.mjs';

export { cell, scale, step } from './scroll-box-samples.mjs';
export const stickyStyle = 'body,p,h6,b,kbd,em{font:10px/16px Ahem}body{margin:0;color:#142a46}p,h6,ul{margin:0;padding:0}ul{list-style:none}h6,section{position:sticky;background-color:#c9507a;color:#ffe9a8}kbd{display:inline-block;background-color:#90dbc7}b{background-color:#ffe9a8}';

const list = values => values.filter(Boolean).join(';');
const tall = (height, fill = '#bee3f8') => '<p style="height:' + height + 'px;background-color:' + fill + '"></p>';
const bar = (style, text = 'XX') => '<h6 style="' + style + '">' + text + '</h6>';
const page = (html, y) => ({ html, scroll: [0, y], boxes: [] });
const box = (html, at) => ({ html, scroll: [0, 0], boxes: [at] });

/** 규칙을 하나씩 담은 화면 */
const rulePages = [
  // 위와 아래에 붙고, 담은 블록의 끝에서 멈춘다.
  ...[0, 20, 70, 150, 1000].map(y => page('<div>' + tall(30) + bar('top:8px') + tall(120, '#a9d18e') + '</div>' + tall(160), y)),
  ...[0, 40, 90, 1000].map(y => page(tall(140) + '<div>' + tall(60, '#a9d18e') + bar('bottom:12px') + tall(30) + '</div>' + tall(120), y)),
  // 위아래를 함께 정하면 위를 먼저 지킨다.
  ...[0, 60, 130].map(y => page(tall(60) + bar('top:10px;bottom:10px;height:110px') + tall(260, '#a9d18e'), y)),
  // 담은 블록의 안쪽 여백과 테두리, 자신의 바깥 여백
  ...[0, 50, 110, 130, 1000].map(y => page('<div style="padding:10px 5px 14px;border:3px solid #142a46">' + bar('top:4px;margin:6px 0 9px') + tall(110, '#a9d18e') + '</div>' + tall(220), y)),
  // 백분율과 음수
  ...[0, 60, 1000].map(y => page(tall(40) + bar('top:25%') + tall(280, '#a9d18e'), y)), ...[60, 90].map(y => page(tall(40) + bar('top:-6px') + tall(280, '#a9d18e'), y)),
  // 스크롤 상자의 안쪽 여백만큼 안에 붙는다. 상자가 바로 담으면 내용의 끝까지 간다.
  ...[0, 30, 90, 1000].map(y => box('<ul style="overflow:auto;width:120px;height:80px;padding:9px 4px 12px;background-color:#f4b183"><li style="height:40px"></li><li>' + bar('top:5px') + '</li><li style="height:150px;background-color:#a9d18e"></li></ul>', [0, y])),
  ...[0, 30, 90, 1000].map(y => box('<ul style="overflow:auto;width:120px;height:80px;padding:9px 4px 12px;background-color:#f4b183"><li style="height:40px"></li>' + bar('top:5px;bottom:3px') + '<li style="height:150px;background-color:#a9d18e"></li></ul>', [0, y])),
  // 옆으로 스크롤하는 상자의 왼쪽과 오른쪽
  ...[0, 25, 80, 1000].map(x => box('<ul style="overflow:auto;display:flex;width:120px;height:40px;background-color:#f4b183">' + bar('left:0;flex:none;width:30px') + '<li style="flex:none;width:150px;height:40px;background-color:#a9d18e"></li>' + bar('right:6px;flex:none;width:30px') + '<li style="flex:none;width:60px"></li></ul>', [x, 0])),
  // 겹친 붙은 상자와 그 안의 스크롤 상자
  ...[0, 40, 70, 90, 120, 170].map(y => page('<div>' + tall(20) + '<section style="top:0;height:76px;background-color:#90dbc7">' + tall(10) + bar('top:30px') + '</section>' + tall(120, '#a9d18e') + '</div>' + tall(200), y)),
  ...[0, 20, 60, 100].map(y => page('<div>' + tall(130) + '<section style="bottom:10px;top:5px;height:70px;background-color:#90dbc7">' + tall(10) + bar('top:25%', 'X<b>X</b>') + tall(20, '#ffe9a8') + bar('bottom:16px') + '</section>' + tall(30, '#a9d18e') + '</div>' + tall(200), y)),
  ...[[0, 0], [40, 0], [40, 60], [90, 30], [90, 1000]].map(([y, at]) => ({ html: '<div>' + tall(20) + '<section style="top:4px;height:90px;background-color:#90dbc7"><ul style="overflow:auto;width:120px;height:80px">' + tall(20) + bar('top:6px') + tall(150, '#f4b183') + '</ul></section>' + tall(120, '#a9d18e') + '</div>' + tall(200), scroll: [0, y], boxes: [[0, at]] })),
  // 붙은 상자를 기준으로 놓은 절대 위치 상자와, 흐름에서 옮긴 상자의 순서
  ...[0, 60].map(y => page(tall(30) + '<h6 style="top:4px;height:20px"><p style="position:absolute;right:-8px;top:10px;width:30px;height:20px;background-color:#90dbc7"></p></h6><p style="position:relative;top:-6px;height:30px;background-color:#ffe9a8">XXXX</p>' + tall(220), y)),
  // 스크롤 상자의 창에서 안쪽 여백을 뺀 크기의 백분율
  ...[0, 40].map(y => box('<ul style="overflow:auto;width:120px;height:80px;padding:10px 0 20px;background-color:#f4b183"><li style="height:30px"></li>' + bar('top:25%') + '<li style="height:150px;background-color:#a9d18e"></li></ul>', [0, y])),
  // `auto` 여백은 담은 블록의 끝에서 지키지 않는다.
  ...[0, 70, 130, 1000].map(x => ({ html: '<div style="width:200px;background-color:#a9d18e">' + bar('left:10px;width:40px;margin:0 auto') + '</div><p style="width:420px;height:20px;background-color:#bee3f8"></p>', scroll: [x, 0], boxes: [] })),
  ...[0, 1000].map(x => ({ html: '<div style="width:200px;margin:0 0 0 220px;background-color:#a9d18e">' + bar('right:10px;width:40px;margin:0 auto') + '</div>', scroll: [x, 0], boxes: [] })),
  // 격자의 항목은 칸이 아니라 격자 전체를 따라간다.
  ...[0, 30, 60, 100].map(y => page('<div style="display:grid;grid-template-columns:60px 80px;gap:4px;background-color:#a9d18e">' + bar('top:2px;align-self:start') + '<p style="height:50px;background-color:#bee3f8"></p><p style="height:70px"></p>' + bar('top:6px;align-self:end') + '</div>' + tall(200), y)),
  // 자르기만 하는 상자 안에서는 문서를 스크롤해도 움직이지 않는다. 화면에 고정한 상자 안에서도 그렇다.
  ...[0, 40].map(y => page(tall(20) + '<div style="overflow:hidden">' + tall(20) + bar('top:0') + tall(60, '#a9d18e') + '</div>' + tall(200), y)),
  ...['top:30px', 'bottom:50px'].map(style => page(tall(20) + '<div style="overflow:hidden;height:90px">' + tall(20) + bar(style) + tall(60, '#a9d18e') + '</div>' + tall(200), 10)),
  ...[0, 40].map(y => page('<div style="position:fixed;top:4px;left:4px;width:80px;height:60px;background-color:#90dbc7"><p style="height:30px"></p>' + bar('top:50px') + bar('bottom:100px') + '</div>' + tall(300), y)),
  // 글자와 밑줄, 인라인 요소의 배경, 목록의 표시와 반투명한 묶음이 소수 자리에 놓인다.
  ...[0, 40, 100].map(y => page(tall(37) + bar('top:3px;text-decoration:underline', 'XX<b>XX</b> XX<br>X<kbd style="width:15px;height:7px"></kbd>X') + tall(97, '#a9d18e') + bar('bottom:7px;line-height:17px', 'X<b>X</b>') + tall(150), y)),
  ...[0, 40, 100].map(y => page('<ol style="margin:0;font:10px/15px Ahem">' + ['', 'position:sticky;top:3px;color:#c9507a', '', 'list-style:square;position:sticky;bottom:5px;color:#2f855a', ''].map(style => '<li style="' + style + '">XX<p style="height:22px"></p></li>').join('') + '</ol>' + tall(200), y)),
  ...[0, 40].map(y => page(tall(37) + bar('top:3px;opacity:.6;border-radius:5px;border:1px solid #142a46;box-shadow:0 2px 0 #142a46', '<b>X</b>X') + tall(300, '#a9d18e'), y)),
  // 소수 자리에 붙은 상자와 그 안의 상자가 내용을 자른다.
  ...['height:37px', 'height:37px;border-radius:9px', 'width:61px;height:37px;padding:3px;border:1px solid #142a46'].flatMap(style => [0, 40].map(y => page(tall(20) + '<section style="top:3px;height:61px"><div style="overflow:hidden;' + style + '">' + tall(50, '#ffe9a8') + '</div></section>' + tall(300, '#a9d18e'), y))),
  ...[0, 40].map(y => page(tall(20) + '<section style="top:3px;height:21px;overflow:hidden;border-radius:9px">' + tall(50, '#ffe9a8') + '</section>' + tall(300, '#a9d18e'), y)),
  // 옆으로도 소수 자리에 붙는다.
  ...[0, 43, 90].map(x => box('<ul style="overflow:auto;display:flex;width:121px;height:40px;background-color:#f4b183"><li style="flex:none;width:21px"></li>' + bar('left:3px;flex:none', '<b>X</b>X') + '<li style="flex:none;width:153px;height:40px;background-color:#a9d18e"></li></ul>', [x, 0])),
  // 오른쪽에서 왼쪽으로 스크롤하는 상자
  ...[0, -30, -1000].map(x => box('<ul style="direction:rtl;overflow:auto;display:flex;width:120px;height:40px;padding:0 6px 0 10px;background-color:#f4b183">' + bar('right:4px;flex:none;width:30px') + '<li style="flex:none;width:150px;height:40px;background-color:#a9d18e"></li>' + bar('left:0;flex:none;width:30px') + '<li style="flex:none;width:60px"></li></ul>', [x, 0])),
  // 인라인 요소에 담긴 상자는 그 요소를 담은 블록을 벗어나지 않는다.
  ...[0, 50].map(y => page(tall(30) + '<div>' + tall(20) + '<p>X<b>X<kbd style="position:sticky;top:4px;width:20px;height:12px"></kbd></b></p></div>' + tall(200), y)),
  // 길이와 백분율을 섞은 거리
  ...['top:calc(10% + 4px)', 'top:calc(1em + 2px)', 'bottom:calc(20% - 6px)', 'top:max(5px, 10%);bottom:min(30px, 50%)'].flatMap(style => [0, 60].map(y => page(tall(40) + bar(style) + tall(280, '#a9d18e'), y))),
  // 줄 안의 상자와 오른쪽에서 왼쪽으로 쓰는 문단
  ...[0, 40].map(y => page(tall(30) + '<p>XX<kbd style="position:sticky;top:4px;width:20px;height:20px"></kbd>XX</p><div style="direction:rtl;background-color:#a9d18e">' + bar('top:26px;width:70px') + '<p style="height:60px"></p></div>' + tall(200), y)),
];

/** 붙은 상자와 스크롤 상자를 무작위로 섞은 문서 */
export function stickyPages({ count = 90, seed = 20291229 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, values) => next() < chance && pick(values);
  const fills = ['#ffe9a8', '#90dbc7', '#a9d18e', '#f4b183', '#bee3f8', '#244878'];
  const text = () => pick(['', 'XX XXX', 'X<b>XX</b>X', 'X<kbd style="width:22px;height:9px"></kbd>X']);
  const paint = () => [maybe(0.8, fills.map(fill => 'background-color:' + fill)), maybe(0.15, ['border-radius:7px', 'border-radius:0 14px 14px 0']), maybe(0.08, ['outline:2px solid #2f855a']), maybe(0.1, ['opacity:.6'])];
  const margin = () => maybe(0.3, ['margin:6px 0', 'margin:0 0 8px 16px', 'margin:-8px 0 0 24px', 'margin:8px 0 16px']);
  const leaf = () => '<p style="' + list(['height:' + pick([24, 40, 64, 88]) + 'px', ...paint(), margin(), maybe(0.2, ['width:64px', 'width:240px']), maybe(0.15, ['position:relative;z-index:1', 'position:relative;left:8px;top:8px', 'position:absolute;right:8px;top:48px;width:24px'])]) + '">' + text() + '</p>';
  const sticky = depth => {
    // 제목은 제목 안에 넣을 수 없으므로 바깥에는 `section`을 쓴다.
    const inner = depth && next() < 0.25 ? (next() < 0.5 ? '<p style="height:8px"></p>' : '') + sticky(0) + (next() < 0.5 ? leaf() : '') : '';
    const style = list([
      maybe(0.8, ['top:0', 'top:8px', 'top:16px', 'top:-6px', 'top:10%']), maybe(0.3, ['bottom:0', 'bottom:8px', 'bottom:-10px']), maybe(0.2, ['left:8px', 'left:0', 'right:0', 'right:8px']), 'height:' + pick(inner ? [40, 56, 72] : [12, 16, 24]) + 'px', maybe(0.3, ['width:56px', 'width:200px']),
      ...paint(), margin(), maybe(0.15, ['z-index:1', 'z-index:-1', 'z-index:2']), maybe(0.1, ['padding:4px 8px', 'border:2px solid #142a46']), maybe(0.06, ['box-shadow:0 3px 0 #142a46', 'overflow:hidden']),
    ]);
    const tag = inner ? 'section' : 'h6';
    return '<' + tag + ' style="' + style + '">' + (inner || text()) + '</' + tag + '>';
  };
  const inside = depth => Array.from({ length: pick([2, 3, 3, 4]) }, () => {
    const kind = next();
    if (kind < 0.3) return sticky(1);
    if (depth && kind < 0.55) return '<div style="' + list([...paint(), margin(), maybe(0.25, ['padding:8px', 'padding:0 8px 16px 0']), maybe(0.15, ['border:3px solid #142a46']), maybe(0.12, ['position:relative', 'overflow:hidden', 'display:flow-root'])]) + '">' + inside(depth - 1) + '</div>';
    if (depth && kind < 0.72) return '<ul style="' + list(['overflow:' + pick(['auto', 'auto', 'auto hidden', 'hidden auto']), 'width:' + pick([96, 128, 144]) + 'px', 'height:' + pick([48, 64, 80]) + 'px', 'background-color:' + pick(fills), maybe(0.35, ['padding:8px', 'padding:0 8px 16px']), maybe(0.25, ['border:2px solid #142a46', 'border-radius:14px']), maybe(0.2, ['display:flex', 'display:grid;grid-template-columns:64px 96px;gap:8px'])]) + '">' + inside(depth - 1) + '</ul>';
    return leaf();
  }).join('');
  const pages = Array.from({ length: count }, () => {
    const html = inside(2) + leaf();
    const boxes = (html.match(/<ul/g) || []).map(() => [next() < 0.4 ? pick([8, 24, 40, 1000]) : 0, next() < 0.8 ? pick([8, 24, 40, 72, 1000]) : 0]);
    return { html, scroll: [next() < 0.2 ? pick([8, 40, 1000]) : 0, next() < 0.8 ? pick([8, 24, 40, 64, 96, 136, 1000]) : 0], boxes };
  });
  return [...pages, ...rulePages];
}
