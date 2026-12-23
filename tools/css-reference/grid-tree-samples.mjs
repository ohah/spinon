// 무작위로 겹친 Grid, Flex와 블록 상자를 만든다. 시드가 같으면 항상 같은 HTML이 나온다.
const tracks = ['20px', '30px', 'auto', 'auto', '1fr', '1fr', '2fr', 'min-content', 'max-content', 'fit-content(25px)',
  'minmax(10px,40px)', 'minmax(0,1fr)', 'minmax(auto,30px)', 'minmax(20px,auto)', 'minmax(min-content,1fr)', '.5fr'];
const repeats = ['repeat(2,auto)', 'repeat(3,1fr)', 'repeat(2,10px 1fr)', 'repeat(auto-fill,30px)',
  'repeat(auto-fit,40px)', 'repeat(auto-fill,minmax(30px,1fr))', '20px repeat(auto-fit,minmax(25px,1fr))'];
const alignments = ['start', 'end', 'center', 'stretch', 'normal'];
const distributions = [...alignments, 'space-between', 'space-around', 'space-evenly'];
const container = [
  [0.25, 'gap', ['4px', '3px 6px', '0 5px']],
  [0.2, 'grid-auto-flow', ['column', 'dense', 'column dense']],
  [0.15, 'grid-auto-rows', ['20px', 'auto 30px', 'minmax(10px,auto)', '1fr']],
  [0.15, 'grid-auto-columns', ['20px', 'min-content', 'minmax(0,1fr)', 'auto 15px']],
  [0.3, 'align-items', [...alignments, 'baseline', 'last baseline']],
  [0.25, 'justify-items', alignments],
  [0.25, 'align-content', distributions],
  [0.25, 'justify-content', distributions],
];
const placement = [
  [0.2, 'grid-column', ['1', '2', '-1', 'span 2', '1 / 3', '2 / span 2', '1 / -1', 'span 2 / -1']],
  [0.2, 'grid-row', ['1', '2', 'span 2', '1 / 3', '2 / span 2', '-1']],
  [0.15, 'align-self', [...alignments, 'baseline']],
  [0.15, 'justify-self', alignments],
  [0.1, 'order', ['-1', '1']],
];
const flex = [
  [0.4, 'flex-direction', ['column', 'column', 'row-reverse']],
  [0.25, 'flex-wrap', ['wrap']],
  [0.3, 'align-items', ['flex-start', 'center', 'flex-end', 'baseline']],
];
const growth = [[0.4, 'flex', ['1', 'none', '0 1 30px', '1 1 auto']]];
const size = [
  [0.22, 'width', ['20px', '40px', '60px', 'min-content', 'max-content', 'fit-content', 'calc(12px + 8px)']],
  [0.2, 'height', ['20px', '40px', '30px']],
  [0.12, 'min-width', ['0', '25px']],
  [0.12, 'max-width', ['20px', '50px']],
  [0.12, 'min-height', ['0', '25px', '50px']],
  [0.1, 'max-height', ['15px', '30px']],
  [0.18, 'margin', ['3px', '2px 5px', 'auto', '0 auto', '-3px']],
  [0.18, 'padding', ['2px', '3px 6px']],
  [0.1, 'border', ['1px solid #244878']],
  [0.12, 'overflow', ['hidden']],
  [0.15, 'box-sizing', ['content-box']],
];
// 너비가 정해진 부모 안에서만 쓴다. 자신을 재는 부모를 기준으로 삼는 백분율은 따로 비교한다.
const percent = [
  [0.2, 'width', ['50%', '100%', 'calc(25% + 10px)']],
  [0.1, 'margin', ['0 10%']],
  [0.1, 'padding', ['5%']],
];

// mulberry32
function generator(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = Math.imul(state ^ (state >>> 15), state | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 2 ** 32;
  };
}

/** 각 문서는 Grid에 넣을 항목 한 개에서 네 개이며 두 겹까지 겹친다. */
export function gridTrees(count, png, seed, extra = []) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const declare = rules => rules
    .filter(([chance]) => next() < chance).map(([, name, values]) => name + ':' + pick(values));
  const list = () => next() < 0.2 ? pick(repeats)
    : Array.from({ length: pick([1, 2, 2, 3]) }, () => pick(tracks)).join(' ');

  function box(depth, parent) {
    const type = next();
    if (type < 0.1) {
      const style = ['display:block', ...declare([[0.5, 'width', ['16px', '30px']], [0.4, 'height', ['12px', '30px']]])];
      return '<img alt="" src="' + png + '" style="' + style.join(';') + '">';
    }
    const style = [...declare(size), ...declare(extra)];
    if (parent === 'grid') style.push(...declare(placement));
    if (parent === 'flex') style.push(...declare(growth));
    let content;
    if (depth > 0 && type < 0.4) {
      style.push('display:grid', ...declare(container));
      if (next() < 0.8) style.push('grid-template-columns:' + list());
      if (next() < 0.4) style.push('grid-template-rows:' + list());
      content = items(depth - 1, 'grid');
    } else if (depth > 0 && type < 0.55) {
      style.push('display:flex', ...declare(flex));
      content = items(depth - 1, 'flex');
    } else if (depth > 0 && type < 0.65) {
      // 너비를 px로 정한 블록이 백분율의 기준이 된다.
      const inner = '<div style="' + [...declare(percent), ...declare(extra)].join(';') + '">' + pick(['H', 'HH H', '']) + '</div>';
      style.push('width:' + pick(['40px', '60px']));
      content = inner + (next() < 0.4 ? box(depth - 1, 'block') : '');
    } else {
      content = pick(['', 'H', 'HH', 'HH HH', 'HHH H', 'H H']);
    }
    return '<div style="' + style.join(';') + '">' + content + '</div>';
  }
  const items = (depth, parent) => Array.from({ length: pick([1, 2, 2, 3, 4]) }, () => box(depth, parent)).join('');
  return Array.from({ length: count }, () => items(2, 'grid'));
}
