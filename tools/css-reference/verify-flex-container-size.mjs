import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { flexTrees } from './flex-tree-samples.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const flex = (style, ...children) => box('display:flex;' + style, ...children);
const image = (style = '') => '<img alt="" src="' + png + '" style="display:block;' + style + '">';
const contents = {
  text: 'HHH HH',
  items: box('', 'HHH H') + box('', 'HH'),
  grow: box('flex:1', 'HH H') + box('flex:none;width:20px', 'H'),
  fixed: box('flex:none;width:50px;height:30px') + box('', 'H'),
  percent: box('width:50%', 'HH H') + box('', 'H'),
  padded: box('padding:6px', 'HH H'),
  image: image('width:60px') + box('', 'HH'),
  nested: flex('', box('', 'HHH HH')),
  stretched: image() + box('', 'HH HH H'),
  tall: box('height:30px;width:20px') + image(),
  low: box('height:30px;flex:0 1 10px', 'HH H') + box('', 'H'),
  gap: box('margin:0 3px;flex:1 1 calc(10px + 6px)', 'HH') + box('padding:calc(1px + 2px)', 'HH H'),
  blockImage: box('', image('width:30px')) + box('', 'HH'),
  basis: box('flex:0 1 70px', 'HHH HH') + box('flex:1 0 20px', 'H'),
  rigid: box('flex:none', 'HHH HH') + box('', 'H'),
  wide: box('flex:1 1 60px', 'H') + box('flex:0 1 60px', 'HH'),
  bounded: box('max-width:40px;margin:0 5px', 'HHH HH') + box('min-width:30px;margin:2px', 'H'),
  keyword: box('width:min-content;flex-grow:1', 'HH HH') + box('flex:1 1 auto;width:max-content;min-width:20px', 'H H'),
  hidden: box('overflow:hidden', 'HHH HH') + box('overflow:hidden;flex:0 0 30px', 'HHH'),
  inner: flex('flex-wrap:wrap', box('', 'HH'), box('', 'HHH')) + box('', 'H'),
  empty: '',
};
const kinds = {
  row: 'display:flex',
  column: 'display:flex;flex-direction:column',
  wrap: 'display:flex;flex-wrap:wrap',
};
const sizes = {
  auto: '',
  lowWidth: 'width:4px',
  lowHeight: 'height:4px',
  lowMaxWidth: 'max-width:4px',
  lowMaxHeight: 'max-height:4px',
  zero: 'width:0',
  contentBox: 'box-sizing:content-box;width:4px;height:4px',
  minContent: 'width:min-content',
  maxContent: 'width:max-content',
  fitContent: 'width:fit-content',
  capped: 'width:max-content;max-width:80px',
  floored: 'width:min-content;min-width:80px',
  minWidth: 'min-width:110px',
  percentWidth: 'width:80%',
  percentHeight: 'height:50%',
  calcPadding: 'padding:calc(2px + 4px) calc(4px + 4px)',
  calcBasis: 'flex:0 1 calc(50px + 20px)',
  widthHeight: 'width:70px;height:40px',
  heightKeyword: 'height:max-content',
  calcWidth: 'width:calc(50px + 20px)',
  calcHeight: 'height:calc(50px + 20px)',
  growHeight: 'flex:1;height:90px',
  grow: 'flex:1',
  lowBasis: 'flex:0 0 4px',
};
const layouts = {
  block: 'display:block;width:90px',
  row: 'display:flex;width:90px',
  wide: 'display:flex;width:240px',
  column: 'display:flex;flex-direction:column;width:90px;height:50px',
  start: 'display:flex;flex-direction:column;align-items:flex-start;width:90px',
  autoColumn: 'display:flex;flex-direction:column;width:90px',
  innerRow: 'display:flex',
  innerColumn: 'display:flex;flex-direction:column',
  innerBlock: 'display:block',
  center: 'display:flex;align-items:center;width:240px;height:70px',
  columnCenter: 'display:flex;flex-direction:column;align-items:center;width:260px;height:120px',
  wrapRow: 'display:flex;flex-wrap:wrap;width:90px',
};

// 항목 하나로 규칙 하나를 확인하는 문서다.
const rules = {
  // 넘친 항목의 정렬
  lastBaselineLow: flex('height:12px;align-items:last baseline', box('', 'HH'), box('height:20px;width:10px', 'H')),
  lastBaselineNarrow: flex('width:12px;flex-direction:column;align-items:last baseline', box('width:20px', 'HH')),
  autoMarginLow: flex('align-items:baseline', image(), flex('height:12px', box('margin-top:auto', 'HHH HH'))),
  betweenReverse: flex('width:30px;flex-direction:row-reverse;justify-content:space-between', box('width:24px;flex:none'), box('width:24px;flex:none')),
  aroundNarrow: flex('width:30px;justify-content:space-around', box('width:24px;flex:none'), box('width:24px;flex:none')),
  linesLow: flex('width:30px;height:30px;flex-wrap:wrap-reverse;align-content:space-between', box('width:24px;height:20px'), box('width:24px;height:20px')),
  // 기준선
  columnMargins: flex('flex-direction:column;align-items:baseline', box('margin-left:3px', 'H'), box('margin-left:12px', 'HH')),
  columnLastMargins: flex('flex-direction:column;flex-wrap:wrap;align-items:last baseline', box('', 'HH HH H'), box('margin:3px 0 0 5px')),
  reverseBaseline: flex('align-items:baseline', box('', 'H'), flex('flex-direction:row-reverse', box('padding-top:9px', 'H'), box('padding-top:2px', 'HH'))),
  columnHidden: flex('align-items:last baseline', image(), flex('flex-direction:column;height:30px', box('overflow:hidden;flex:0 0 4px', 'HH HH H'))),
  emptyHidden: flex('align-items:baseline', box('', 'HH H'), box('min-height:40px', box('overflow:hidden;height:10px'))),
  // 늘고 줄어드는 크기
  fractionRest: flex('width:100px', box('flex:.4 .3 30px;min-width:0'), box('flex:0 1 20px', 'HH')),
  fractionGap: flex('width:100px;gap:10px', box('flex:.4 .3 30px'), box('flex:.1 .1 20px')),
  fractionShrink: flex('width:60px;gap:10px', box('flex:.4 .3 80px;min-width:0'), box('flex:0 .2 40px;min-width:0')),
  imageMaximum: flex('width:30px;align-items:flex-start', image('max-width:20px;min-width:0'), box('flex:0 1 24px;min-width:0')),
  imageMinimum: flex('width:60px', image('min-width:30px;flex:.2 1 auto;height:10px'), box('flex:.4 .3 10px;min-width:0')),
  imageColumn: flex('flex-direction:column;height:60px;align-items:flex-start', image('min-height:30px;flex:.2 1 auto'), box('flex:.4 1 10px;min-height:0')),
  // 세로 Flex의 줄
  columnLines: flex('flex-direction:column;flex-wrap:wrap;height:30px;align-items:flex-start', box('height:20px', 'HHH HH'), box('height:20px', 'HH')),
  columnMaximum: flex('flex-direction:column;flex-wrap:wrap;max-height:30px', box('height:20px', 'HHH HH'), box('height:20px', 'HH')),
  columnFit: flex('flex-direction:column;flex-wrap:wrap;width:52px;align-items:flex-end', flex('', image('flex:1'), box('flex:1 0 30px', 'HHH HH')), box('margin:2px', 'HH HH H')),
  columnPercent: flex('flex-direction:column;flex-wrap:wrap;height:50%', box('height:18px;width:40px'), box('height:18px;width:30px')),
  columnOverlap: flex('flex-direction:column;flex-wrap:wrap', box('height:24px;width:20px'), box('height:60px;width:20px'), box('height:0;width:20px;margin:-3px 0')),
  // 확정되지 않은 높이
  crossedLimits: box('', box('min-height:20px;max-height:10px', image('width:16px;height:50%'))),
  crossedColumn: box('', flex('flex-direction:column;min-height:20px;max-height:10px', box('flex:1;width:10px'), box('flex:0 0 50%;width:10px'))),
  growHeight: flex('flex-direction:column', box('flex:1;height:90px', 'H'), box('height:10px')),
  // 블록 밖으로 나가는 여백
  marginMaximum: box('', box('max-height:10px', box('margin:7px 0;height:24px')), box('height:5px')),
  marginMinimum: box('', box('min-height:24px', box('margin:7px 0;height:24px')), box('height:5px')),
  marginFixed: box('', box('height:40px', box('margin:7px 0;height:24px')), box('height:5px')),
  marginImage: box('', image('height:0;margin:4px 0'), box('height:5px')),
};
const trees = flexTrees(400, png, 20261223);
const mix = Object.fromEntries(trees.map((html, i) => ['tree' + i, html]));
Object.assign(contents, rules, mix);

const samples = [];
const names = { kind: Object.keys(kinds), size: Object.keys(sizes), layout: Object.keys(layouts) };
let turn = 0;
const add = (content, kind, size, layout) => samples.push({
  tag: turn++ % 3 === 2 ? 'button' : 'div', kind, content, size, layout: names.layout[layout % names.layout.length],
});
for (const [i, content] of Object.keys(contents).entries()) {
  if (content in mix) {
    add(content, names.kind[i % 3], names.size[i % names.size.length], i * 5);
  } else if (content in rules) {
    for (const [k, kind] of names.kind.entries()) for (let n = 0; n < 4; ++n) add(content, kind, 'auto', i + k + n * 3);
  } else {
    for (const [k, kind] of names.kind.entries()) {
      for (const [s, size] of names.size.entries()) add(content, kind, size, i + k * 5 + s * 7);
    }
  }
}
const mark = { style: 'width:30px;height:30px;flex:none', text: '' };
const outer = 'display:flex;align-items:flex-start;width:200px';
verifyBoxes('flex-container-size', samples, {
  rules: [['kind', 'kinds'], ['size', 'sizes']],
  tables: { contents, kinds, sizes, layouts },
  wrappers: { innerRow: outer, innerColumn: outer, innerBlock: outer },
  peers: Object.fromEntries(names.layout.filter(name => !/block/i.test(name)).map(name => [name, mark])),
});
