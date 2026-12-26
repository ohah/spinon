import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 136];
export const scale = 2.625;
export const buttonStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p{margin:4px}button{font-family:Ahem}b{font-weight:400}.d button:disabled{color:#c53030}.d button:enabled{margin:0 6px}.d :disabled>b{color:#2f855a}';

const button = (style = '', content = 'XX', rest = '') => '<button' + rest + (style && ' style="' + style + '"') + '>' + content + '</button>';
/** 무작위 문서에서는 드문 것 */
const cases = [
  '<p>' + button() + ' ' + button('', 'X', ' disabled') + ' X</p>',
  '<div style="color-scheme:dark;background:#1a202c;color:#fff;padding:4px">' + button() + ' ' + button('', 'X', ' disabled') + '</div>',
  '<div style="background:#f6ad55;padding:4px">' + button('', 'X', ' disabled') + ' ' + button('opacity:.5') + '</div>',
  // 배경이나 테두리, 둥근 모서리를 하나라도 정하면 CSS의 상자가 된다
  ...['background:#bee3f8', 'background:none', 'background-color:transparent', 'background-image:none', 'background-repeat:no-repeat', 'border:1px solid #2f855a', 'border:0', 'border-color:#c53030', 'border-style:solid', 'border-width:4px', 'border-top:3px solid', 'border-radius:6px', 'border-radius:0', 'border-bottom-left-radius:9px', 'border-inline-start-color:#c53030', 'appearance:none', '-webkit-appearance:none', 'all:unset', 'background:inherit', 'border:initial', 'border:unset', 'appearance:none;display:inline', 'border-image:none', 'border:3px outset', 'border:2px inset #2f855a']
    .map(style => '<p>' + button(style) + ' ' + button(style, 'X', ' disabled') + '</p><p style="color-scheme:dark">' + button(style) + '</p>'),
  // 나머지를 정하면 기본 모양이 남는다
  ...['padding:0', 'padding:4px 12px', 'color:#c53030', 'font-size:22px', 'font:inherit', 'line-height:30px', 'width:60px;height:40px', 'width:60px;box-sizing:content-box', 'margin:6px', 'box-shadow:0 2px 4px #718096', 'box-shadow:inset 0 0 0 3px #e53e3e', 'outline:2px solid #3182ce', 'appearance:auto', 'appearance:button', 'appearance:textfield', 'background:revert', 'border:revert;color:#2b6cb0', 'border:revert-layer', 'overflow:hidden', 'visibility:hidden', 'position:relative;top:3px;left:5px', 'display:block', 'display:inline', 'display:flex', 'display:grid', 'display:list-item', 'display:inline-table', 'display:inline-flex', 'text-align:right;width:70px']
    .map(style => '<p>X' + button(style) + 'X</p><p>' + button(style, 'X', ' disabled') + '</p>'),
  // 아주 작으면 테두리를 그리지 않는다
  '<p>' + [2, 3, 4, 5, 6, 7].map(size => button('padding:0;width:' + size + 'px;height:20px', '')).join(' ') + '</p><p>' + [1, 2, 3, 4, 5, 6].map(size => button('padding:0;width:20px;height:' + size + 'px', '', size % 2 ? ' disabled' : '')).join(' ') + '</p>',
  '<p>' + button('padding:0', '') + ' ' + button('', '') + ' ' + button('padding:0;width:0;height:0', '') + '</p>',
  // 못 쓰는 버튼을 고르는 선택자
  '<p class="d">' + button('', 'X<b>X</b>') + button('', 'X<b>X</b>', ' disabled') + button('', 'X', ' disabled="false"') + '</p>',
  // 글자 크기는 반올림하지 않는다
  '<p style="font-size:13.3333px">' + 'X<i style="display:inline-block;width:4px;height:8px;background:#c53030"></i>'.repeat(6) + '</p><p style="font-size:1.27em">XX<b style="font-size:77.7%">XX' + button('font-size:1.3em') + '</b></p>',
];

/** 버튼을 놓은 문서를 무작위로 만든다. */
export function buttonPages({ count = 150, seed = 20291227 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const some = (chance, values) => next() < chance ? pick(values) : '';
  const plain = ['padding:0', 'padding:4px 12px', 'padding:.5em', 'color:#c53030', 'font-size:22px', 'font-size:11px', 'line-height:30px', 'line-height:1.5', 'width:60px', 'height:34px', 'min-width:50%', 'margin:6px', 'margin:0 -3px', 'box-shadow:0 2px 4px #718096', 'box-shadow:0 0 0 3px #90cdf4,inset 0 -3px #f6ad55', 'outline:2px solid #3182ce;outline-offset:2px', 'appearance:auto', 'opacity:.5', 'overflow:hidden', 'position:relative;top:3px', 'vertical-align:middle', 'vertical-align:top', 'text-align:left', 'display:block', 'letter-spacing:2px', 'box-sizing:content-box;width:40px', 'color-scheme:dark', 'white-space:nowrap;width:40px', 'text-decoration:underline'];
  const styled = ['background:#bee3f8', 'background:transparent', 'background:linear-gradient(90deg,#f6ad55,#4fd1c5)', 'border:1px solid #2f855a', 'border:0', 'border:3px double', 'border-color:#c53030', 'border-width:1px 4px', 'border-style:inset', 'border-radius:6px', 'border-radius:50%', 'appearance:none', 'border-bottom:4px solid #2c5282', 'border:0;background:#2b6cb0;color:#fff;border-radius:8px;padding:6px 10px'];
  const content = () => pick([
    ...Array(4).fill(() => pick(['X', 'XX', 'X X', 'XXX XX'])), () => '', () => 'X<br>XX', () => '<b>X</b>X', () => '<span style="color:#2f855a">X</span>', () => '<i style="display:inline-block;width:10px;height:8px;background:#ed8936"></i> X', () => '<div style="background:#fefcbf">X</div>', () => '<span style="font-size:22px">X</span>',
  ])();
  const one = () => button([some(.5, plain), some(.35, plain), some(.45, styled)].filter(Boolean).join(';'), content(), some(.25, [' disabled']));
  const line = () => Array.from({ length: pick([1, 2, 2]) }, () => pick(['', '', 'X ', '<span style="font-size:24px">X</span>']) + one()).join(pick(['', ' ']));
  const block = () => pick([
    ...Array(4).fill(() => '<p>' + line() + '</p>'),
    () => '<div style="display:flex;' + pick(['', 'gap:6px', 'align-items:center;height:50px', 'justify-content:space-between', 'align-items:baseline']) + '">' + one() + one() + '</div>',
    () => '<div style="display:flex;flex-direction:column;' + pick(['', 'align-items:flex-start', 'align-items:center']) + '">' + one() + one() + '</div>',
    () => '<div style="display:grid;grid-template-columns:' + pick(['1fr 1fr', '60px auto', 'auto']) + ';gap:4px">' + one() + one() + '</div>',
    () => '<p style="text-align:' + pick(['center', 'right']) + '">' + line() + '</p>', () => '<p style="line-height:0;padding:9px 0">' + line() + '</p>', () => '<p dir="rtl">' + one() + '</p>',
    () => '<div style="background:#2d3748;color:#fff;color-scheme:dark">' + line() + '</div>', () => '<div style="background:#fbd38d;font-size:12px">' + line() + '</div>',
    () => '<div style="overflow:hidden;height:20px;border-radius:8px;padding-left:9px;background:#edf2f7">' + line() + '</div>',
  ])();
  const random = Array.from({ length: count - cases.length }, () => ({ html: Array.from({ length: pick([2, 3]) }, block).join('') }));
  return [...cases.map(html => ({ html })), ...random];
}
