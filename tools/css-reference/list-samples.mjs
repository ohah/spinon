import { generator } from './flex-tree-samples.mjs';

const types = ['1', 'a', 'A', 'i', 'I', 'disc', 'square'];
const styles = ['decimal', 'decimal-leading-zero', 'lower-alpha', 'upper-alpha', 'lower-latin', 'upper-latin', 'lower-roman', 'upper-roman', 'lower-greek',
  'disc', 'circle', 'square', 'none', "'- '", '"→"'];

/** 번호를 세는 규칙이 섞인 목록. 항목마다 표시의 글을 비교한다. */
export function markerLists() {
  const next = generator(20270501);
  const pick = values => values[Math.floor(next() * values.length)];
  const list = depth => {
    const tag = pick(['ul', 'ol', 'ol', 'ol', 'menu']);
    const attributes = (tag === 'ol' && next() < 0.35 ? ' start="' + pick([0, -3, 5, 26, 98, 3998, 'x']) + '"' : '') + (tag === 'ol' && next() < 0.25 ? ' reversed' : '')
      + (next() < 0.3 ? ' type="' + pick(types) + '"' : '') + (next() < 0.3 ? ' style="list-style-type:' + pick(styles).replaceAll('"', '&quot;') + '"' : '');
    const items = Array.from({ length: 2 + Math.floor(next() * 4) }, () => {
      const own = (next() < 0.15 ? ' value="' + pick([0, -1, 7, 27, 702, 703, 4000]) + '"' : '') + (next() < 0.08 ? ' hidden' : '')
        + (next() < 0.08 ? ' type="' + pick(types) + '"' : '') + (next() < 0.08 ? ' style="list-style-type:' + pick(styles).replaceAll('"', '&quot;') + '"' : '')
        + (next() < 0.05 ? ' style="display:block"' : '');
      const item = '<li' + own + '>X' + (depth < 3 && next() < 0.25 ? list(depth + 1) : '') + '</li>';
      return next() < 0.1 ? '<div>' + item + '</div>' : item;
    });
    return '<' + tag + attributes + '>' + items.join('') + '</' + tag + '>';
  };
  // 쓸 수 없는 번호로 넘어가는 자리
  const edges = [['upper-roman', 3998, 4], ['lower-roman', 0, 2], ['lower-alpha', -1, 3], ['lower-greek', 23, 4], ['decimal-leading-zero', -1, 12]]
    .map(([style, start, count]) => '<ol start="' + start + '" style="list-style-type:' + style + '">' + '<li>X</li>'.repeat(count) + '</ol>');
  return [...Array.from({ length: 80 }, () => list(0)), ...edges];
}

export const cell = [240, 96];
/** 표시의 자리와 색을 비교할 목록 */
export const listCards = [
  '<ul><li>XX</li><li>X</li></ul>', '<ol><li>XX</li><li>X</li></ol>', '<ol start="9" style="padding-left:90px"><li>XX</li><li>X</li></ol>',
  '<ul><li>X<ul><li>X<ul><li>X</li></ul></li></ul></li></ul>', '<ul><li style="padding-left:20px;border-left:4px solid #244878">X</li><li style="padding:6px 0">X</li></ul>',
  ...['center', 'right', 'justify'].map(align => '<ul style="text-align:' + align + '"><li>X XX</li></ul>'),
  '<ul dir="rtl"><li>XX</li></ul>', '<ol dir="rtl" style="padding-right:80px"><li>XX</li></ol>', '<ul><li></li><li>X</li></ul>', '<ul><li><div></div></li><li>X</li></ul>',
  '<ul><li><div style="height:10px;background-color:#90dbc7"></div></li><li>X</li></ul>', '<ul><li style="background-color:#ffe9a8"></li><li>X</li></ul>', '<ul><li style="height:10px"></li><li>X</li></ul>',
  '<ul><li style="overflow:hidden">XX</li><li>X</li></ul>', '<ul style="overflow:hidden;padding-left:14px"><li>XX</li></ul>', '<ul style="display:flex;padding:0"><li style="margin-left:30px">X</li><li style="margin-left:30px">X</li></ul>',
  '<ul style="display:grid;gap:4px"><li>X</li><li>X</li></ul>', '<ul><li><ul><li>X</li></ul></li></ul>', '<ul><li style="text-indent:30px">X</li></ul>',
  '<ul><li><p style="margin:0;font-size:30px;line-height:40px">X</p></li></ul>', '<ul style="padding-top:2px"><li><p style="margin:12px 0">X</p></li><li><p style="margin:12px 0">X</p></li></ul>', '<ul><li hidden>X</li><li>X</li><li>X</li></ul>',
  '<ul><li style="line-height:44px">X</li><li>X</li></ul>', '<ul><li><br>X</li></ul>', '<ul><li style="display:flex">X</li><li style="display:block">X</li><li>X</li></ul>',
  '<ul style="color:#c9507a"><li>X</li><li style="color:#244878">X</li></ul>', '<ul><li style="color:rgb(36 72 120 / .5)">X</li></ul>', '<ul><li><span style="color:#c9507a">X</span></li></ul>',
  '<ul style="font-size:16px"><li>X</li><li style="font-size:30px;line-height:40px">X</li></ul>', '<ul style="font-size:12px"><li>X</li><li>X</li></ul>', '<ul><li style="font-size:11px;list-style-type:circle">X</li><li style="font-size:26px;list-style-type:square">X</li></ul>',
  '<ul style="list-style:none;padding:0"><li>X</li></ul>', '<ul style="list-style:square"><li>X</li></ul>', '<ol style="list-style-type:upper-roman;padding-left:120px"><li value="8">X</li></ol>',
  '<ul style="list-style-type:\'X \'"><li>X</li></ul>', '<section><li>X</li><li>X</li></section>', '<menu><li>X</li></menu>', '<ul><li>XX XX XX XX XX XX</li><li>X</li></ul>',
  '<div style="display:list-item;margin-left:40px;list-style-type:square">X</div>', '<ul><li><h3 style="margin:0;font-weight:normal;font-size:30px;line-height:40px">X</h3>X</li></ul>', '<ul><li>X<p style="margin:0">X</p></li></ul>', '<ul style="border-left:3px solid #244878"><li style="margin-left:-10px">X</li></ul>',
];
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0;font-family:Ahem;font-size:20px;line-height:28px;color:#142a46}ul,ol,menu{margin:0}';
