import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { textSpacingTrees } from './text-spacing-tree-samples.mjs';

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
  nbsp: 'HH\u00a0H HH\u00a0HH H',
  span: 'HH <span style="letter-spacing:5px">H HH</span> HHH <span style="word-spacing:7px">H H</span>',
  nested: 'H<span style="letter-spacing:.2em">HH <span style="font-size:24px;letter-spacing:inherit">H H</span></span>H H',
  scaled: 'H H<span style="font-size:24px">HH HHHH</span>H H',
  blocks: 'HH H' + box('height:4px') + 'HHH HH H' + box('text-indent:6px', 'H HH') + 'H',
  inherited: box('margin:0 6px', 'HH HHH' + box('width:50%', 'HH H')),
  reset: box('letter-spacing:normal;word-spacing:0', 'HH H HHH H') + box('text-indent:0', 'H HH'),
  row: box('display:flex;gap:4px', 'HH H', box('flex:1', 'H HH')),
  grid: box('display:grid;grid-template-columns:1fr 1fr', 'H', box('', 'HH HH'), box('justify-self:end', 'H H')),
};
contents.button = '<button style="display:block;box-sizing:border-box;width:90px;margin:0;border:0;padding:2px 4px;font:inherit">HH H HHH</button>';
const spacings = {
  normal: '',
  wide: 'letter-spacing:3px',
  tight: 'letter-spacing:-2px',
  relative: 'letter-spacing:.1em',
  percent: 'letter-spacing:12.5%',
  sum: 'letter-spacing:calc(10% - 1px)',
  words: 'word-spacing:9px',
  wordsTight: 'word-spacing:-5px',
  wordsPercent: 'word-spacing:50%',
  both: 'letter-spacing:1.5px;word-spacing:4px',
};
const indents = {
  none: '',
  length: 'text-indent:20px',
  negative: 'text-indent:-12px',
  percent: 'text-indent:15%',
  sum: 'text-indent:calc(10% + 4px)',
  relative: 'text-indent:-.5em',
};
const aligns = { start: '', center: 'text-align:center', end: 'text-align:end', justify: 'text-align:justify' };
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
const mix = Object.fromEntries(textSpacingTrees(png).map((html, i) => ['tree' + i, html]));
const names = Object.fromEntries(Object.entries({ contents, spacings, indents, aligns, flows, directions, sizes, layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
Object.assign(contents, mix);

const samples = [];
const at = (key, turn) => names[key][turn % names[key].length];
let turn = 0;
for (const content of names.contents) {
  for (const spacing of names.spacings) {
    for (const indent of names.indents) {
      for (let i = 0; i < 2; i++, turn++) {
        samples.push({
          tag: 'div', content, spacing, indent, align: at('aligns', turn), flow: at('flows', Math.floor(turn / 4)),
          direction: at('directions', Math.floor(turn / 3)), size: at('sizes', turn * 4), layout: at('layouts', turn),
        });
      }
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  samples.push({
    tag: 'div', content, spacing: at('spacings', i), indent: 'none', align: 'start', flow: 'normal',
    direction: 'ltr', size: 'auto', layout: at('layouts', i),
  });
}
verifyBoxes('root-html-text-spacing', samples, {
  folder: 'c16',
  texts: true,
  rules: [['spacing', 'spacings'], ['indent', 'indents'], ['align', 'aligns'], ['flow', 'flows'],
    ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents, spacings, indents, aligns, flows, directions, sizes, layouts },
  wrappers: { inner: 'display:flex;align-items:flex-start;width:200px' },
  peers: Object.fromEntries(names.layouts.map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
