import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const contents = {
  text: 'HHH HH',
  word: 'HHHH',
  blocks: '<div>HHH HH</div><div>HH</div>',
  mixed: 'HH<div>HHH H</div>H',
  image: '<img alt="" src="' + png + '" style="display:block;width:60px"><div>HH</div>',
  flex: '<div style="display:flex;gap:4px"><div>HHH</div><div>HH</div></div>',
  padded: '<div style="padding:6px">HH H</div>',
  margin: '<div style="overflow:hidden"><div style="margin:8px 0">HH</div></div><div>H</div>',
  empty: '',
};
const sizes = {
  auto: '',
  short: 'height:20px',
  maximum: 'max-height:20px',
  minHeight: 'min-height:0',
  minWidth: 'min-width:0',
  basis: 'flex:0 1 30px',
  basisZero: 'flex:1 1 0px',
  basisWide: 'flex:0 1 130px',
  fixedBasis: 'flex:0 0 70px',
  grow: 'flex:1',
  keyword: 'width:max-content',
  maxWidth: 'max-width:40px',
};
const layouts = {
  block: 'display:block;width:90px',
  row: 'display:flex;width:90px',
  low: 'display:flex;width:240px;height:20px',
  column: 'display:flex;flex-direction:column;width:90px;height:50px',
  wrap: 'display:flex;flex-wrap:wrap;width:90px',
  baseline: 'display:flex;width:240px;align-items:baseline',
  last: 'display:flex;width:240px;align-items:last baseline',
  autoColumn: 'display:flex;flex-direction:column;width:90px',
  innerRow: 'display:flex',
  innerColumn: 'display:flex;flex-direction:column',
};
const samples = [];
for (const [tag, names] of [['div', Object.keys(contents)], ['button', ['text', 'blocks']]]) {
  for (const overflow of ['visible', 'hidden']) {
    for (const content of names) {
      for (const size of Object.keys(sizes)) {
        for (const layout of Object.keys(layouts)) samples.push({ tag, overflow, content, size, layout });
      }
    }
  }
}

for (const overflow of ['visible', 'hidden']) {
  for (const layout of Object.keys(layouts)) {
    // 안쪽 Flex에 놓인 이미지는 넘침 처리와 무관하게 너비가 달라 따로 다룬다.
    if (layout.startsWith('inner')) continue;
    for (const size of Object.keys(sizes)) samples.push({ tag: 'img', overflow, content: 'png', size, layout });
  }
}
contents.png = png;

const mark = { style: 'width:30px;height:30px;flex:none', text: '' };
const peer = { style: 'font-family:Ahem;font-size:32px;line-height:60px', text: 'H' };
const outer = 'display:flex;align-items:flex-start;width:200px';
verifyBoxes('overflow-box-size', samples, {
  rules: [['overflow'], ['size', 'sizes']],
  tables: { contents, sizes, layouts },
  wrappers: { innerRow: outer, innerColumn: outer },
  peers: {
    row: mark, low: mark, column: mark, wrap: mark, autoColumn: mark, innerRow: mark, innerColumn: mark,
    baseline: peer, last: peer,
  },
});
