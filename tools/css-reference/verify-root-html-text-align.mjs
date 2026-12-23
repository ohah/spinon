import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { textAlignTrees } from './text-align-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const contents = {
  letter: 'H',
  words: 'HH HHH H HH HHHH',
  overflow: 'H HHHHHHHHHHHH HH',
  korean: '한글 문장은 띄어쓰기에서 줄을 바꾼다',
  mixed: '한글 HH 문장 H',
  han: '漢字H、かな HH 한글漢字 H文H H',
  edges: '  HH   H  HHH ',
  breaks: 'HH H\n H  HH HHH\n\nHHH H\n',
  span: 'HH <span>H HH</span> HHH <span>H</span>',
  color: 'H<span style="color:#a21848">HH HHHH</span>H H',
  blocks: 'HH H' + box('height:4px') + 'HHH HH H' + box('text-align:right', 'H HH') + 'H',
  inherited: box('margin:0 6px', 'HH HHH' + box('width:50%', 'HH H')),
  reset: box('text-align:start', 'HH H HHH H') + box('text-align:center', 'H HH'),
  row: box('display:flex;gap:4px', 'HH H', box('flex:1', 'H HH')),
  grid: box('display:grid;grid-template-columns:1fr 1fr', 'H', box('', 'HH HH'), box('justify-self:end', 'H H')),
};
contents.button = '<button style="display:block;box-sizing:border-box;width:90px;margin:0;border:0;padding:2px 4px;font:inherit">HH H HHH</button>';
const aligns = Object.fromEntries(['start', 'end', 'left', 'right', 'center', 'justify']
  .map(value => [value, 'text-align:' + value]));
const flows = {
  normal: '',
  nowrap: 'white-space:nowrap',
  pre: 'white-space:pre',
  lines: 'white-space:pre-line',
};
const directions = { ltr: '', rtl: 'direction:rtl' };
const sizes = {
  auto: '',
  narrow: 'width:50px',
  fraction: 'width:91.7px',
  percent: 'width:70%',
  minContent: 'width:min-content',
  maxContent: 'width:max-content',
  fitContent: 'width:fit-content',
  limited: 'min-width:60px;max-width:110px',
  edges: 'width:100px;padding:3px 11px 5px 7px;border:2px solid #244878',
};
const layouts = {
  block: 'display:block;width:130px',
  row: 'display:flex;width:130px',
  rowGrow: 'display:flex;width:190px',
  column: 'display:flex;flex-direction:column;width:130px',
  columnStart: 'display:flex;flex-direction:column;align-items:flex-start;width:130px',
  cell: 'display:grid;grid-template-columns:100px auto;width:150px',
  inner: 'display:block',
};
const mix = Object.fromEntries(textAlignTrees(png).map((html, i) => ['tree' + i, html]));
const names = Object.fromEntries(Object.entries({ contents, aligns, flows, directions, sizes, layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
Object.assign(contents, mix);

const samples = [];
const add = (content, align, flow, direction, size, layout) =>
  samples.push({ tag: 'div', align, flow, direction, size, content, layout });
let turn = 0;
for (const content of names.contents) {
  for (const align of names.aligns) {
    for (const flow of names.flows) {
      for (const direction of names.directions) {
        for (let i = 0; i < 3; i++, turn++) {
          add(content, align, flow, direction, names.sizes[turn * 4 % names.sizes.length],
            names.layouts[turn % names.layouts.length]);
        }
      }
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  add(content, names.aligns[i % names.aligns.length], 'normal', 'ltr', 'auto', names.layouts[i % names.layouts.length]);
}
verifyBoxes('root-html-text-align', samples, {
  folder: 'c16',
  texts: true,
  rules: [['align', 'aligns'], ['flow', 'flows'], ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents, aligns, flows, directions, sizes, layouts },
  wrappers: { inner: 'display:flex;align-items:flex-start;width:200px' },
  peers: Object.fromEntries(names.layouts.map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
