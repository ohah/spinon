import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { ratioTrees } from './ratio-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const image = style => '<img alt="" src="' + png + '" style="display:block;' + style + '">';
const contents = {
  empty: '',
  word: 'H',
  wrapped: 'HH HHH H',
  tall: box('width:20px;height:70px'),
  percent: box('width:50%;height:50%', 'H'),
  filled: box('height:100%') + 'H',
  nested: box('aspect-ratio:2', 'H') + box('width:20px;aspect-ratio:1'),
  image: image('width:50%'),
  picture: image('height:100%'),
  row: box('display:flex;height:100%', box('aspect-ratio:1'), box('', 'HH')),
  grid: box('display:grid;grid-template-columns:auto 1fr;gap:3px', box('aspect-ratio:1', 'H'), box('', 'HH')),
};
const ratios = {
  square: 'aspect-ratio:1',
  wide: 'aspect-ratio:2 / 1',
  photo: 'aspect-ratio:3 / 2',
  video: 'aspect-ratio:16 / 9',
  tall: 'aspect-ratio:1 / 3',
  decimal: 'aspect-ratio:.4',
  natural: 'aspect-ratio:auto',
  naturalWide: 'aspect-ratio:auto 2',
  naturalTall: 'aspect-ratio:auto 1 / 2',
  zero: 'aspect-ratio:0 / 1',
};
const sizes = {
  auto: '',
  width: 'width:60px',
  height: 'height:40px',
  both: 'width:50px;height:30px',
  percentWidth: 'width:50%',
  percentHeight: 'height:50%',
  calc: 'width:calc(25% + 12px)',
  minimumWidth: 'height:20px;min-width:70px',
  maximumWidth: 'max-width:50px',
  minimumHeight: 'width:30px;min-height:48px',
  maximumHeight: 'max-height:36px',
  limits: 'min-width:30px;max-width:80px;min-height:24px;max-height:44px',
  flooredHeight: 'width:80px;min-height:0;max-height:20px',
  padded: 'width:60px;padding:5px 9px',
  contentBox: 'width:40px;box-sizing:content-box;padding:4px 6px;border:2px solid #244878',
  clipped: 'width:60px;overflow:hidden',
  minContent: 'width:min-content;height:36px',
  maxContent: 'width:max-content',
  fitContent: 'width:fit-content;min-height:30px',
  margins: 'height:32px;margin:3px auto 5px',
};
const layouts = {
  block: 'display:block;width:120px',
  padded: 'display:block;width:120px;padding:5px 9px 7px;border:3px solid #244878',
  row: 'display:flex;width:120px;height:64px',
  rowStart: 'display:flex;align-items:flex-start;width:120px',
  column: 'display:flex;flex-direction:column;width:120px;height:140px',
  columnStart: 'display:flex;flex-direction:column;align-items:flex-start;width:120px',
  cell: 'display:grid;grid-template-columns:100px;grid-template-rows:60px',
  cellStart: 'display:grid;grid-template-columns:1fr auto;align-items:start;width:120px',
  innerBlock: 'display:block',
  innerRow: 'display:flex',
};
const trees = ratioTrees(png);
const mix = Object.fromEntries(trees.map((html, i) => ['tree' + i, html]));
Object.assign(contents, mix);

const names = Object.fromEntries(Object.entries({ ratios, sizes, layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
const samples = [];
const add = (content, ratio, size, layout) => samples.push({ tag: 'div', ratio, size, content, layout });
const fixed = Object.keys(contents).filter(content => !(content in mix));
for (const [r, ratio] of names.ratios.entries()) {
  for (const [s, size] of names.sizes.entries()) {
    for (const [l, layout] of names.layouts.entries()) {
      add(fixed[(r * 3 + s * 5 + l) % fixed.length], ratio, size, layout);
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  add(content, 'natural', i % 2 ? 'auto' : 'percentWidth', names.layouts[i % names.layouts.length]);
}
const mark = { style: 'width:30px;height:20px', text: '' };
const outer = 'display:flex;align-items:flex-start;width:200px';
verifyBoxes('root-html-aspect-ratio', samples, {
  folder: 'c07',
  rules: [['ratio', 'ratios'], ['size', 'sizes']],
  tables: { contents, ratios, sizes, layouts },
  wrappers: { innerBlock: outer, innerRow: outer },
  peers: Object.fromEntries(names.layouts.map(name => [name, mark])),
});
