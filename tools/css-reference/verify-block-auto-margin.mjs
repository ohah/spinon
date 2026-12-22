import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { flexTrees } from './flex-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const flex = (style, ...children) => box('display:flex;' + style, ...children);
const image = (style = '') => '<img alt="" src="' + png + '" style="display:block;' + style + '">';
const contents = {
  text: 'HHH HH',
  blocks: box('', 'HH H') + box('width:20px;margin:0 auto', 'H'),
  image: image('width:30px;margin:0 auto') + box('margin:3px 0', 'H'),
  flex: flex('width:50px;margin:0 auto', box('', 'H'), box('', 'H')) + box('', 'HH'),
  gaps: box('margin:7px auto auto;width:24px;height:10px') + box('margin:5px 4px 6px auto;height:10px;width:50%'),
  percent: box('margin:5% 10% 0;padding:3%', 'H') + image('width:50%;margin:0 0 5% auto;padding:0 5%'),
  shrink: flex('', box('margin:0 10%;padding:0 5%', 'HH H'), box('margin:auto 5% 0 calc(10% - 2px)', 'H')),
  collapsed: box('padding-bottom:3px', box('margin:3px 0 5px')) + box('margin:4px 0 0', 'H'),
  negative: box('margin:-4px 0 -3px'),
  empty: '',
};
const kinds = {
  block: 'display:block',
  hidden: 'display:block;overflow:hidden',
  row: 'display:flex',
  column: 'display:flex;flex-direction:column',
};
const margins = {
  center: 'margin:0 auto',
  all: 'margin:auto',
  left: 'margin-left:auto',
  right: 'margin-right:auto',
  top: 'margin-top:auto',
  vertical: 'margin:auto 0',
  spaced: 'margin:6px auto 10px',
  leftRest: 'margin:0 12px 0 auto',
  rightRest: 'margin:0 auto 0 12px',
  negativeRight: 'margin:0 -12px 0 auto',
  negativeLeft: 'margin:-4px auto 0 -12px',
  percent: 'margin:0 10% 0 auto',
  calc: 'margin:0 auto 0 calc(5% + 4px)',
  percentSides: 'margin:0 10%',
  percentVertical: 'margin:10% 0',
  percentNegative: 'margin:0 -10%',
  percentPadding: 'padding:10%',
  percentPaddingSides: 'padding:0 20% 0 5%',
  calcPadding: 'padding:calc(5% + 3px) 4px',
};
const sizes = {
  auto: '',
  fixed: 'width:44px',
  half: 'width:50%',
  full: 'width:100%',
  wide: 'width:170px',
  capped: 'width:100%;max-width:60px',
  maximum: 'max-width:60px',
  maximumPercent: 'max-width:60%',
  minimum: 'min-width:150px',
  minContent: 'width:min-content',
  maxContent: 'width:max-content',
  fitContent: 'width:fit-content',
  calc: 'width:calc(50% - 6px)',
  contentBox: 'box-sizing:content-box;width:40px;height:20px',
  zero: 'width:0;height:0',
};
const layouts = {
  block: 'display:block;width:120px',
  padded: 'display:block;width:120px;padding:5px 9px 7px;border:3px solid #244878',
  hidden: 'display:block;width:120px;height:50px;overflow:hidden',
  tall: 'display:block;width:120px;min-height:90px',
  row: 'display:flex;width:120px',
  column: 'display:flex;flex-direction:column;width:120px;height:140px',
  innerBlock: 'display:block',
  innerPadded: 'display:block;padding:4px;min-width:80px',
  innerColumn: 'display:flex;flex-direction:column',
};
const trees = flexTrees(400, png, 20261224, true);
const mix = Object.fromEntries(trees.map((html, i) => ['tree' + i, html]));
Object.assign(contents, mix);

const names = Object.fromEntries(Object.entries({ kind: kinds, margin: margins, size: sizes, layout: layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
const samples = [];
let turn = 0;
const add = (content, kind, margin, size, layout) => samples.push({
  tag: turn++ % 3 === 2 ? 'button' : 'div', kind, content, margin, size,
  layout: names.layout[layout % names.layout.length],
});
const fixed = Object.keys(contents).filter(content => !(content in mix));
for (const [m, margin] of names.margin.entries()) {
  for (const [s, size] of names.size.entries()) {
    for (const [l] of names.layout.entries()) {
      const n = m + s * 2 + l;
      add(fixed[n % fixed.length], names.kind[(m + s + l) % names.kind.length], margin, size, l);
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  add(content, names.kind[i % 4], names.margin[i % names.margin.length], names.size[(i * 7) % names.size.length], i * 5);
}
const mark = { style: 'width:30px;height:20px;margin:3px auto 0', text: '' };
const outer = 'display:flex;align-items:flex-start;width:200px';
verifyBoxes('block-auto-margin', samples, {
  rules: [['kind', 'kinds'], ['size', 'sizes'], ['margin', 'margins']],
  tables: { contents, kinds, margins, sizes, layouts },
  wrappers: { innerBlock: outer, innerPadded: outer, innerColumn: outer },
  peers: Object.fromEntries(names.layout.map(name => [name, mark])),
});
