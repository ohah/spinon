import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const image = style => '<img alt="" src="' + png + '" style="display:block;' + style + '">';
const contents = {
  cells: box('', 'H') + box('', 'HH') + box('', 'H') + box('', 'HHH'),
  wrapped: box('', 'HH H HHH') + box('', 'H H') + box('height:10px'),
  spans: box('grid-column:span 2', 'HHH HH') + box('', 'H') + box('grid-row:span 2', 'H H') + box('', 'HH'),
  lines: box('grid-column:2;grid-row:2', 'H') + box('grid-column:1 / 3', 'HH H') + box('grid-row:1 / span 2', 'H'),
  negative: box('grid-column:-2 / -1', 'H') + box('grid-row:-1', 'HH') + box('grid-column:1 / -1', 'H HH') + box('', 'H'),
  implicit: box('grid-column:4', 'H') + box('grid-column:span 3', 'HH H') + box('grid-row:3', 'H'),
  order: box('order:1', 'HHH') + box('', 'H') + box('order:-1;width:20px', 'HH') + box('grid-row:2', 'H'),
  aligned: box('align-self:center;justify-self:end', 'H') + box('align-self:end;width:50%', 'HH') +
    box('justify-self:center;height:14px') + box('align-self:stretch;justify-self:start', 'HH H'),
  limits: box('min-width:50px', 'H') + box('max-width:24px', 'HHH') + box('min-width:0;overflow:hidden', 'HHHH') + box('max-height:16px', 'HH HH'),
  margins: box('margin:0 auto', 'H') + box('margin:4px 6px', 'HH') + box('margin:auto 0 0 auto;width:24px', 'H') + box('padding:3px 5px', 'H H'),
  images: image('width:30px') + box('', 'H') + image('height:12px') + box('', image('width:16px'), 'HH'),
  nested: box('display:grid;grid-template-columns:auto 1fr;gap:3px', box('', 'H'), box('', 'HH H')) +
    box('display:flex;flex-wrap:wrap', box('', 'HH'), box('', 'HHH')) + box('', box('margin:4px 0', 'H'), box('', 'HH')),
  anonymous: 'HH H' + box('', 'H') + 'H',
  hidden: box('display:none', 'HHH') + box('', 'HH') + box('grid-column:2', 'H'),
};
const columns = {
  none: '',
  fixed: 'grid-template-columns:40px 30px',
  auto: 'grid-template-columns:auto auto',
  fractions: 'grid-template-columns:1fr 2fr',
  flexible: 'grid-template-columns:minmax(0,1fr) auto',
  content: 'grid-template-columns:min-content max-content',
  fit: 'grid-template-columns:fit-content(30px) 1fr',
  bounded: 'grid-template-columns:minmax(20px,50px) minmax(auto,30px)',
  percent: 'grid-template-columns:25% 1fr',
  repeated: 'grid-template-columns:repeat(3,1fr)',
  fill: 'grid-template-columns:repeat(auto-fill,30px)',
  fitted: 'grid-template-columns:repeat(auto-fit,minmax(40px,1fr))',
  mixed: 'grid-template-columns:20px repeat(auto-fill,minmax(20px,1fr)) 10px',
  named: 'grid-template-columns:[a] 30px [b] 1fr [c] auto [d]',
  calc: 'grid-template-columns:calc(20% + 10px) auto',
  small: 'grid-template-columns:.3fr .4fr',
};
const rows = {
  none: '',
  fixed: 'grid-template-rows:20px 30px',
  auto: 'grid-template-rows:auto 1fr',
  fractions: 'grid-template-rows:1fr 2fr',
  content: 'grid-template-rows:min-content fit-content(20px)',
  fill: 'grid-template-rows:repeat(auto-fill,20px)',
  bounded: 'grid-template-rows:minmax(10px,auto) minmax(0,1fr)',
  implicit: 'grid-auto-rows:30px auto',
  percent: 'grid-template-rows:50% auto',
};
const grids = Object.fromEntries(Object.entries({
  plain: '',
  gap: 'gap:4px 6px',
  gapPercent: 'gap:10%',
  tall: 'height:120px;align-content:space-between',
  centered: 'width:110px;height:110px;place-content:center;place-items:center',
  column: 'grid-auto-flow:column;grid-auto-columns:minmax(10px,auto)',
  dense: 'grid-auto-flow:dense;gap:2px',
  minimum: 'min-height:90px;align-content:stretch;justify-content:stretch',
  padded: 'width:100px;padding:4px 8px;border:2px solid #244878',
  evenly: 'justify-content:space-evenly;align-items:end;justify-items:start',
  shrunk: 'width:fit-content;column-gap:5px',
  baseline: 'align-items:baseline',
}).map(([name, style]) => [name, 'display:grid;' + style]));
const layouts = {
  block: 'display:block;width:120px',
  padded: 'display:block;width:120px;padding:5px 9px 7px;border:3px solid #244878',
  row: 'display:flex;width:120px',
  column: 'display:flex;flex-direction:column;width:120px;height:140px',
  cell: 'display:grid;grid-template-columns:120px;height:130px',
  innerBlock: 'display:block',
  innerColumn: 'display:flex;flex-direction:column',
};
const trees = gridTrees(800, png, 20261225);
const mix = Object.fromEntries(trees.map((html, i) => ['tree' + i, html]));
Object.assign(contents, mix);

const names = Object.fromEntries(Object.entries({ columns, rows, grid: grids, layout: layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
const samples = [];
const add = (content, column, row, grid, layout) => samples.push({
  tag: 'div', columns: column, rows: row, grid, content, layout: names.layout[layout % names.layout.length],
});
const fixed = Object.keys(contents).filter(content => !(content in mix));
for (const [c, column] of names.columns.entries()) {
  for (const [r, row] of names.rows.entries()) {
    for (const [g, grid] of names.grid.entries()) {
      const n = c * 5 + r * 3 + g;
      add(fixed[n % fixed.length], column, row, grid, c + r + g);
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  add(content, names.columns[i % names.columns.length], names.rows[(i * 5) % names.rows.length],
    names.grid[(i * 7) % names.grid.length], i * 3);
}
const mark = { style: 'width:30px;height:20px', text: '' };
const outer = 'display:flex;align-items:flex-start;width:200px';
verifyBoxes('root-html-grid', samples, {
  folder: 'c11',
  rules: [['columns', 'columns'], ['rows', 'rows'], ['grid', 'grids']],
  tables: { contents, columns, rows, grids, layouts },
  wrappers: { innerBlock: outer, innerColumn: outer },
  peers: Object.fromEntries(names.layout.map(name => [name, mark])),
});
