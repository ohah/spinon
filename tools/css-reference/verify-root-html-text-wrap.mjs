import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { textWrapTrees } from './text-wrap-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const contents = {
  long: 'HHHHHHHHHHHH',
  words: 'HH HHH H HH HHHH',
  overflow: 'H HHHHHHHHHHHH HH',
  korean: '한글문장은 띄어쓰기에서만 줄을바꿀수 있다',
  mixed: '한글HH문장 HHH한글 H',
  punctuation: '가격(HH)은, HHH-HHH 입니다. HH/HHH',
  quotes: '“글”에서 H“글”H “HH”한글 한“글”한 H-HH%(H)',
  han: '漢字H、かなHH 한글漢字ー文H H',
  edges: '  HH   H  HHH   ',
  spaces: 'HH        HH',
  breaks: 'HH H\n H  HHHHHHHH HHH  \n\nHHH H\n',
  nbsp: 'HH\u00a0H\u00a0HHH\u00a0HH H',
  zero: 'HHH\u200bHHH\u200bHHHHHH H',
  span: 'HH<span style="letter-spacing:2px">HHHHHHHH</span>HHH <span>H H</span>',
  scaled: 'H H<span style="font-size:24px">HHHHH HH</span>HH H',
  blocks: 'HHHHHHHHH H' + box('height:4px') + 'HHH  HHHHHHHH ' + box('white-space:normal', 'H  HHHHHHHHHH') + 'H ',
  inherited: box('margin:0 6px', 'HH HHHHHHHHHH ' + box('width:50%', 'HHHHHH')),
  row: box('display:flex;gap:4px', 'HHHHH H', box('flex:1', 'HHHHHH HH')),
  grid: box('display:grid;grid-template-columns:1fr 1fr', 'HHHHHHH', box('', 'HH HHHHHH'), box('justify-self:end', 'H H')),
};
contents.button = '<button style="display:block;box-sizing:border-box;width:90px;margin:0;border:0;padding:2px 4px;font:inherit">HH H HHH</button>';
const wraps = {
  normal: '',
  anywhere: 'overflow-wrap:anywhere',
  breakWord: 'overflow-wrap:break-word',
};
const breaks = { normal: '', keepAll: 'word-break:keep-all', breakAll: 'word-break:break-all' };
const flows = {
  normal: '',
  nowrap: 'white-space:nowrap',
  pre: 'white-space:pre',
  lines: 'white-space:pre-line',
  preWrap: 'white-space:pre-wrap',
  spaces: 'white-space:break-spaces',
};
const aligns = { start: '', center: 'text-align:center', end: 'text-align:end', justify: 'text-align:justify' };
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
const mix = Object.fromEntries(textWrapTrees(png).map((html, i) => ['tree' + i, html]));
const names = Object.fromEntries(Object.entries({ contents, wraps, breaks, flows, aligns, directions, sizes, layouts })
  .map(([key, table]) => [key, Object.keys(table)]));
Object.assign(contents, mix);

// 보존한 공백을 오른쪽에서 왼쪽으로 쓰는 문단에 놓는 규칙은 다루지 않는다.
const preserved = ['pre', 'preWrap', 'spaces'];
const samples = [];
const at = (key, turn) => names[key][turn % names[key].length];
let turn = 0;
for (const content of names.contents) {
  for (const wrap of names.wraps) {
    for (const word of names.breaks) {
      for (const flow of names.flows) {
        for (let i = 0; i < 3; i++, turn++) {
          samples.push({
            tag: 'div', content, wrap, word, flow, align: at('aligns', Math.floor(turn / 2)),
            direction: preserved.includes(flow) ? 'ltr' : at('directions', Math.floor(turn / 5)), size: at('sizes', turn * 4), layout: at('layouts', turn),
          });
        }
      }
    }
  }
}
for (const [i, content] of Object.keys(mix).entries()) {
  samples.push({
    tag: 'div', content, wrap: at('wraps', i), word: 'normal', flow: 'normal', align: 'start',
    direction: 'ltr', size: 'auto', layout: at('layouts', i),
  });
}
verifyBoxes('root-html-text-wrap', samples, {
  folder: 'c16',
  texts: true,
  words: true,
  rules: [['wrap', 'wraps'], ['word', 'breaks'], ['flow', 'flows'], ['align', 'aligns'],
    ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents, wraps, breaks, flows, aligns, directions, sizes, layouts },
  wrappers: { inner: 'display:flex;align-items:flex-start;width:200px' },
  peers: Object.fromEntries(names.layouts.map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
