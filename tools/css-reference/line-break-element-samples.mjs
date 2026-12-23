import { generator } from './flex-tree-samples.mjs';
import { decorations } from './inline-box-samples.mjs';

const wrap = (style, ...children) => '<span style="' + style + '">' + children.join('') + '</span>';
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';
const big = 'font-size:24px;line-height:38px';
const edges = 'border:2px solid #244878;padding:0 5px';

/** `br`이 놓이는 자리를 바꾼 내용. 글의 처음과 끝, 공백과 요소의 경계에서 규칙이 달라진다. */
export const contents = {
  between: 'HH H<br>HHH HH',
  spaced: 'HH H  <br>  HHH HH',
  last: 'HH H<br>',
  lastTwice: 'HH H<br><br>',
  lastSpaced: 'HH H<br>\n  ',
  only: '<br>',
  twice: '<br><br>',
  first: '<br>HH H',
  blank: 'HH<br><br>H<br> <br>HH',
  wrapped: 'HH HHH H HHHH HH<br>HHHH H HH HHH H',
  hidden: 'HH <br style="display:none">HH<br hidden>H',
  block: 'HH<br style="display:block;margin:9px;padding:3px">HH',
  styled: 'HH<br style="font-size:30px;line-height:60px;letter-spacing:9px">HH<br style="font-size:30px;line-height:60px">',
  korean: '한글을 나누어<br>두 줄로 쓴다',
  insideEnd: wrap(big, 'HH<br>') + 'HH',
  insideStart: 'HH' + wrap(big, '<br>HH'),
  insideOnly: 'HH' + wrap(big, '<br>') + 'HH',
  insideLast: 'HH ' + wrap(big, 'H<br>'),
  insideAlone: wrap(big, '<br>'),
  edgesMiddle: 'HH ' + wrap(edges, 'HH<br>HHH') + ' H',
  edgesEnd: 'HH ' + wrap(edges, 'HH<br>') + 'HHH',
  edgesStart: 'HH ' + wrap(edges, '<br>HH') + ' HHH',
  edgesNested: 'H ' + wrap(edges, 'H ' + wrap(edges, 'HH<br>H') + '<br>HH') + ' H',
  beforeBlock: 'HH<br>' + box('height:7px') + 'HH',
  afterBlock: box('height:7px') + '<br>HH',
  aroundBlock: 'HH' + box('height:7px') + '<br>' + box('height:7px') + '<br>HH<br>',
  paragraphs: box('margin:6px 0', 'HH<br>HHH') + box('margin:6px 0', '<br>') + box('margin:6px 0', 'H<br>'),
  row: box('display:flex;gap:5px', 'HH<br>H', box('', 'HHH<br><br>H'), '<br>HH'),
  rowAlone: box('display:flex;gap:5px;align-items:center', box('height:50px;width:9px'), 'H<br>HH<br>'),
  baselines: box('display:flex;direction:ltr;gap:5px;align-items:last baseline', box(big, 'H'), box('', 'HH<br>H')),
  grid: box('display:grid;gap:4px;justify-items:start', 'HH<br>H', box('', 'HHH<br><br>H'), '<br>HH', box('', 'H'), '<br>'),
  gridColumns: box('display:grid;grid-template-columns:auto auto;justify-content:start', ' H <br> HH <br> ', box('', 'H'), box('', 'H'), '<br><br>'),
  rowHidden: box('display:flex;gap:5px', 'HH', '<br hidden>', 'H', box('display:none', 'H'), '<br>', 'HHH'),
  rowLast: box('display:flex;gap:5px', box('', 'H'), '<br>'),
  cells: box('display:grid;grid-template-columns:auto 1fr;gap:4px', box('', 'HH<br>H'), box('', 'H<br>')),
  widest: wrap(edges, 'HH HHHHHH H') + '<br>H ' + wrap(edges, 'HHH HHHHHHH H<br>') + 'HH',
  widestFirst: wrap(edges, 'HHHHHHH H<br>HH HHH H') + '<br>H',
  lineFeeds: wrap(edges, 'HH HHHHHH H') + '\nH ' + wrap(edges, 'HHHHHHH\nHHH H\n<br>') + 'HH',
  lineFeedInside: 'H ' + wrap(edges, 'H HHHHHHH\nHH H') + '<br>HH',
  code: '<pre style="margin:0">H  H\n<br>HH<br>\n H</pre>',
};

/** 요소를 아무렇게나 겹친 문단에 `br`을 넣는다. */
export function lineBreakTrees(count = 500, seed = 20270118) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const styles = Object.keys(decorations).filter(name => name !== 'negative').map(name => decorations[name]);
  const words = () => Array.from({ length: 1 + Math.floor(next() * 3) }, () => 'H'.repeat(1 + Math.floor(next() * 5))).join(' ');
  const inline = depth => {
    const parts = [];
    for (let i = 1 + Math.floor(next() * 4); i > 0; --i) {
      const chance = next();
      if (chance < 0.35) parts.push('<br>');
      else parts.push(depth > 0 && chance < 0.65 ? wrap(pick(styles), words() + inline(depth - 1)) : words());
      if (next() < 0.4) parts.push(' ');
    }
    return parts.join('');
  };
  return Array.from({ length: count }, () => inline(2));
}

const flows = {
  normal: '', nowrap: 'white-space:nowrap', pre: 'white-space:pre', preLine: 'white-space:pre-line',
  preWrap: 'white-space:pre-wrap', breakSpaces: 'white-space:break-spaces', anywhere: 'overflow-wrap:anywhere',
  breakAll: 'word-break:break-all',
};
const aligns = { start: '', center: 'text-align:center', end: 'text-align:end', justify: 'text-align:justify' };
const directions = { ltr: '', rtl: 'direction:rtl' };
const sizes = {
  auto: '', narrow: 'width:70px', wide: 'width:180px', minContent: 'width:min-content', maxContent: 'width:max-content',
  indent: 'width:120px;text-indent:18px', height: 'height:30px;width:110px', edges: 'width:100px;padding:3px 11px 5px 7px;border:2px solid #244878',
};
const layouts = {
  block: 'display:block;width:150px',
  row: 'display:flex;width:190px;align-items:flex-start',
  column: 'display:flex;flex-direction:column;align-items:flex-start;width:150px',
  cell: 'display:grid;grid-template-columns:auto 1fr;width:190px',
};

/** 내용마다 공백 처리와 정렬, 크기를 돌려 가며 조건을 만든다. */
export function lineBreakSamples(trees) {
  const at = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  let turn = 0;
  const sample = (content, flow) => {
    const item = {
      tag: 'div', content, flow, align: at(aligns, turn / 3),
      // 보존한 공백을 오른쪽에서 왼쪽으로 쓰는 문단에 놓는 규칙은 다루지 않는다.
      direction: ['pre', 'preWrap', 'breakSpaces'].includes(flow) ? 'ltr' : at(directions, turn / 7),
      size: at(sizes, turn * 3), layout: at(layouts, turn),
    };
    turn += 1;
    return item;
  };
  const samples = Object.keys(contents).flatMap(content => Object.keys(flows)
    .flatMap(flow => [sample(content, flow), sample(content, flow), sample(content, flow)]));
  samples.push(...Object.keys(trees).map((content, i) => sample(content, i % 5 ? 'normal' : 'nowrap')));
  // 끝나는 여백은 줄바꿈 앞에 있는 가장 긴 낱말에 더해 최소 너비를 정한다.
  samples.push(...['widest', 'widestFirst', 'lineFeeds', 'lineFeedInside'].flatMap(content => Object.keys(flows)
    .map(flow => ({ ...sample(content, flow), size: 'minContent', layout: 'block' }))));
  return { flows, aligns, directions, sizes, layouts, samples };
}
