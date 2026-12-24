import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 96];
export const scales = [1, 2.625];
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0;font-family:Ahem;font-size:10px;line-height:10px;color:#142a46}section{background-color:#ffe9a8}article{background-color:#90dbc7}aside{background-color:#d5dde5}p{margin:0;background-color:#ffffff}';

const colors = ['#244878', '#c9507a', '#ff000080', 'currentcolor'];
const styles = ['solid', 'solid', 'solid', 'double', 'none'];

/** 논리 속성과 물리 속성을 아무 순서로나 쓴 상자. 뒤의 선언이 앞의 선언을 덮는다. */
export function logicalCards() {
  const next = generator(20271225);
  const pick = values => values[Math.floor(next() * values.length)];
  const px = limit => Math.floor(next() * limit) + 'px';
  const gap = () => pick([px(12), px(12), '5%', 'calc(4% + 2px)', '1em', 'var(--gap)', 'var(--none, 7px)']);
  const line = () => pick(['1.5px', '2px', '3px', '5px', '6px', 'thin', 'thick', 'var(--line)', 'calc(1px + .1em)']);
  const size = () => pick(['40px', '64px', '50%', '80%', 'calc(100% - 24px)', 'min(70%, 90px)', 'var(--size)']);
  const side = pick => pick(['-start', '-end']);
  const declaration = () => {
    const axis = pick(['inline', 'inline', 'block']);
    const physical = pick(['top', 'right', 'bottom', 'left', 'left', 'right']);
    const value = pick([
      () => 'margin-' + axis + side(pick) + ':' + pick([gap(), gap(), '-6px']),
      () => 'margin-' + axis + ':' + pick([gap(), gap() + ' ' + gap(), axis === 'inline' ? 'auto' : '3px']),
      () => 'padding-' + axis + side(pick) + ':' + gap(),
      () => 'padding-' + axis + ':' + pick([gap(), gap() + ' ' + gap()]),
      () => 'border-' + axis + side(pick) + ':' + line() + ' ' + pick(styles) + ' ' + pick(colors),
      () => 'border-' + axis + ':' + line() + ' ' + pick(styles) + ' ' + pick(colors),
      () => 'border-' + axis + '-width:' + pick([line(), line() + ' ' + line()]) + ';border-' + axis + '-style:' + pick(['solid', 'solid double']),
      () => 'border-' + axis + side(pick) + '-width:' + line(),
      () => 'border-' + axis + side(pick) + '-color:' + pick(colors),
      () => pick(['', 'min-', 'max-']) + 'inline-size:' + size(),
      () => pick(['', 'min-', 'max-']) + 'block-size:' + pick(['20px', '34px', '0']),
      () => 'inset-inline:' + px(9),
      () => 'margin-' + physical + ':' + gap(),
      () => 'padding-' + physical + ':' + gap(),
      () => 'border-' + physical + ':' + line() + ' solid ' + pick(colors),
      () => 'border-width:' + line(),
      () => 'width:' + size(),
    ])();
    return next() < 0.12 ? value.split(';').map(part => part + ' !important').join(';') : value;
  };
  const box = (tag, count, content) => '<' + tag + (next() < 0.35 ? ' dir="' + pick(['rtl', 'rtl', 'ltr']) + '"' : '')
    + ' style="' + [...Array.from({ length: count }, declaration), ...next() < 0.3 ? ['box-sizing:border-box'] : []].join(';') + '">' + content + '</' + tag + '>';
  return Array.from({ length: 180 }, () => '<div style="--gap:9px;--line:3.5px;--size:72px;width:150px">'
    + box('section', 2 + Math.floor(next() * 4), box('article', 1 + Math.floor(next() * 4), 'X') + (next() < 0.5 ? box('aside', 1 + Math.floor(next() * 3), 'XX') : '')) + '</div>');
}
