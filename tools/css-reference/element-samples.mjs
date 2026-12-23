import { flexTrees, generator } from './flex-tree-samples.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const blocks = ['address', 'article', 'aside', 'blockquote', 'dd', 'div', 'dl', 'dt', 'figcaption', 'figure',
  'footer', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'header', 'hgroup', 'nav', 'p', 'pre', 'search', 'section'];
const inlines = ['abbr', 'b', 'big', 'cite', 'code', 'data', 'dfn', 'em', 'i', 'kbd', 'label', 'samp', 'small',
  'span', 'strong', 'time', 'tt', 'var', 'x-chip'];
const wrap = (tag, content, attributes = '') => '<' + tag + (attributes && ' ' + attributes) + '>' + content + '</' + tag + '>';

/** 요소를 겹치거나 속성을 붙인 내용을 이름표로 만든다. */
export function elementContents() {
  const contents = {};
  for (const outer of blocks) {
    contents[outer] = wrap(outer, 'HH H HHH') + 'H';
    for (const inner of blocks) contents[outer + '-' + inner] = wrap(outer, 'HH' + wrap(inner, 'HHH H') + wrap(inner, 'H'));
  }
  for (const [i, outer] of inlines.entries()) {
    for (const [j, inner] of inlines.entries()) {
      const block = blocks[(i * 5 + j) % blocks.length];
      contents[outer + '-' + inner] = wrap(block, 'H ' + wrap(outer, 'HH ' + wrap(inner, 'HHH H') + 'H') + ' HH');
    }
  }
  const attributes = {
    hidden: 'hidden', hiddenFalse: 'hidden="false"', shown: 'hidden style="display:block"',
    rtl: 'dir="rtl"', upper: 'dir="RTL"', unknown: 'dir="right"',
  };
  for (const tag of blocks) {
    for (const [name, text] of Object.entries(attributes)) {
      contents[tag + '-' + name] = wrap(tag, 'HHH H', text) + wrap(tag, 'H HH' + wrap('p', 'HHH'));
    }
    contents[tag + '-ltr'] = wrap('div', wrap(tag, 'HHH H', 'dir="ltr"') + wrap(tag, 'H'), 'dir="rtl"');
    contents[tag + '-flex'] = wrap(tag, 'H' + wrap('p', 'HH') + wrap('dd', 'H'), 'style="display:flex"');
    contents[tag + '-reset'] = wrap(tag, 'HH' + wrap('small', 'H'), 'style="margin:0;font:inherit;padding:2px"');
  }
  for (const tag of inlines) contents[tag + '-hidden'] = 'HH ' + wrap(tag, 'HHH', 'hidden') + ' H';
  // 글꼴이 monospace로 바뀌는 자리마다 크기의 기본값이 달라진다.
  const outers = ['', 'font-size:20px', 'font-size:1.5em', 'font-size:large', 'font-size:80%', 'font-family:monospace',
    'font-family:monospace;font-size:20px', 'font-family:monospace,serif'];
  const inners = ['', 'font-size:1em', 'font-size:2em', 'font-size:18px', 'font-size:smaller', 'font-size:x-large',
    'font-size:medium', 'font-family:serif', 'font-family:monospace,monospace', 'font-family:inherit;margin:1em 0'];
  for (const [i, outer] of outers.entries()) {
    for (const [j, inner] of inners.entries()) {
      for (const tag of ['pre', 'code', 'small']) {
        // 이름으로 정한 크기에 비율을 곱하고 고정폭 글꼴로 바꾸면 Stylo와 Chrome의 크기가 다르다.
        if (outer === 'font-size:large' && (tag === 'small' || ['font-size:1em', 'font-size:2em', 'font-size:smaller'].includes(inner))) continue;
        const child = wrap(tag, 'HH' + wrap('kbd', 'H') + wrap('big', 'HH'), 'style="' + inner + '"');
        contents['font' + i + j + tag] = wrap(i % 2 ? 'h3' : 'div', 'H ' + child, 'style="' + outer + '"');
      }
    }
  }
  // 겹친 깊이를 제한하지 않는다.
  for (const depth of [3, 5, 12, 40]) {
    contents['deep' + depth] = 'H' + '<span>H '.repeat(depth) + '</span>'.repeat(depth) + 'H';
  }
  return contents;
}

// p 안에는 블록을 넣을 수 없다. h4~h6는 1px보다 작은 여백의 계산 오차가 겹친 깊이만큼 쌓여서 뺀다.
const containers = blocks.filter(tag => !['p', 'h4', 'h5', 'h6'].includes(tag));

/** 무작위 문서의 div를 다른 요소로 바꾸고 글자의 일부를 인라인 요소로 감싼다. */
export function elementTrees(png, count = 300, seed = 20270104) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const rename = html => {
    const open = [];
    return html.replace(/<(\/?)div|>(H[H ]*)(?=<)/g, (match, close, text) => {
      if (text) return next() < 0.4 ? '>H ' + wrap(pick(inlines), text) : match;
      if (close) return '</' + open.pop();
      // dd와 dt는 겹치면 바깥 요소가 먼저 닫혀서 뒤의 닫는 태그가 문서 밖의 요소를 닫는다.
      const nested = open.some(tag => ['dd', 'dt'].includes(tag));
      open.push(next() < 0.3 ? 'div' : pick(nested ? containers.filter(tag => !['dd', 'dt'].includes(tag)) : containers));
      return '<' + open.at(-1);
    });
  };
  const flex = ['display:block', 'display:flex', 'display:flex;flex-direction:column'];
  const grid = ['display:grid;grid-template-columns:auto 1fr', 'display:grid;gap:5px'];
  const place = outers => (html, i) =>
    wrap('div', rename(html), 'style="width:' + (120 + i % 5 * 30) + 'px;' + outers[i % outers.length] + '"');
  return [...flexTrees(count, png, seed + 1).map(place(flex)), ...gridTrees(count, png, seed + 2).map(place(grid))];
}

const sizes = {
  auto: '',
  narrow: 'width:90px',
  maxContent: 'width:max-content',
  edges: 'width:200px;padding:3px 7px;border:2px solid #244878',
};
const layouts = {
  block: 'display:block;width:300px',
  row: 'display:flex;width:300px',
  column: 'display:flex;flex-direction:column;align-items:flex-start;width:300px',
  cell: 'display:grid;grid-template-columns:auto 1fr;width:300px',
};

/** 내용마다 카드의 크기와 부모 배치를 돌려 가며 조건을 만든다. */
export function elementSamples(contents, trees) {
  const names = Object.keys(layouts);
  const at = (table, turn) => Object.keys(table)[turn % Object.keys(table).length];
  const samples = Object.keys(contents).map((content, i) => ({
    tag: 'div', content, size: at(sizes, i), layout: at(layouts, Math.floor(i / 4)),
  }));
  // 요소 자신이 부모와 여백을 합치거나 항목이 될 때도 확인한다. pre는 카드의 글꼴에 따라 크기가 달라서 뺀다.
  for (const tag of blocks.filter(tag => tag !== 'pre')) {
    for (const layout of names) samples.push({ tag, content: tag === 'p' ? 'deep3' : 'address-p', size: 'auto', layout });
  }
  for (const content of Object.keys(trees)) samples.push({ tag: 'div', content, size: 'auto', layout: 'block' });
  return { sizes, layouts, samples };
}
