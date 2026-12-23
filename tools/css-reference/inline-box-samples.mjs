import { generator } from './flex-tree-samples.mjs';

const wrap = (style, ...children) => '<span style="' + style + '">' + children.join('') + '</span>';
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';

/** 인라인 상자에 지정하는 배경과 테두리, 여백 */
export const decorations = {
  plain: 'background-color:#ffad52',
  sides: 'padding:0 5px;background-color:#ffad52',
  uneven: 'padding:3px 7px 2px 4px;background-color:#90dbc7',
  border: 'border:2px solid #244878',
  left: 'border-left:4px solid #244878;padding-left:3px',
  right: 'border-right:3px solid #244878;margin-right:5px',
  margin: 'margin:0 6px 0 3px;background-color:#a7d6ff',
  negative: 'margin:0 -4px;padding:1px;background-color:#a7d6ff',
  tall: 'margin:9px 2px;border:1px solid #244878;padding:12px 4px;background-color:#90dbc7',
  large: 'font-size:24px;padding:1px 4px;background-color:#ffad52',
  small: 'font-size:12px;line-height:30px;border:1px solid #244878',
  spaced: 'letter-spacing:2px;word-spacing:3px;padding:0 3px;background-color:#90dbc7',
};
const names = Object.keys(decorations);

/** 문장에서 인라인 상자가 놓이는 자리를 바꾼 내용을 이름표로 만든다. */
export function inlineBoxContents() {
  const contents = {};
  for (const [i, name] of names.entries()) {
    const one = (...children) => wrap(decorations[name], ...children);
    const other = (...children) => wrap(decorations[names[(i + 1) % names.length]], ...children);
    const third = (...children) => wrap(decorations[names[(i + 5) % names.length]], ...children);
    Object.assign(contents, Object.fromEntries(Object.entries({
      middle: 'HH ' + one('HHH') + ' HH',
      wrapped: 'H ' + one('HHH HH HHHH H HH') + ' HH H',
      glued: 'HH' + one('HH HH') + 'HH H ' + one('H') + 'H',
      spaces: 'HH' + one(' HH H ') + 'HH ' + one(' H') + ' H',
      ends: one('HH HH') + ' HH H ' + one('HHHH'),
      whole: one('HHH HH H HHHH'),
      long: 'HH ' + one('HHHHHHHHHHHHHHH') + ' HH',
      nested: 'H ' + one('H ' + other('HH ' + third('HH') + ' HH') + ' H') + ' H',
      starts: 'HHH ' + one(other('HH HHH') + ' H') + one(third('H')) + ' HH',
      adjacent: one('HH') + other('HHH') + ' ' + third('H') + one('H H'),
      korean: '한글 ' + one('문장의 가운데를') + ' 강조하고 ' + other('H') + ' 쓴다',
      blocks: 'H ' + one('HH H') + box('height:4px') + one('HHH HH') + ' H ' + box('padding:1px', 'H ' + other('HH')) + third('H'),
      child: box('margin:0 4px', 'HH ' + one('HH H') + ' HHH') + box('width:50%', one('HHH')),
      row: box('display:flex;gap:4px', 'HH ' + one('H HH'), box('flex:1', one('HH') + ' ' + other('HH'))),
    }).map(([key, html]) => [name + '-' + key, html])));
  }
  return contents;
}

/**
 * 인라인 상자를 아무렇게나 겹친 문단을 만든다. 넘친 줄 바로 뒤에서 음수 여백으로 시작하는 요소는
 * Chrome이 앞 낱말까지 다음 줄로 보내는데, 이 규칙은 다루지 않아서 뺀다.
 */
export function inlineBoxTrees(count = 600, seed = 20270105) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const styles = names.filter(name => name !== 'negative');
  const words = () => Array.from({ length: 1 + Math.floor(next() * 4) }, () => 'H'.repeat(1 + Math.floor(next() * 5))).join(' ');
  const inline = depth => {
    const parts = [];
    for (let i = 1 + Math.floor(next() * 3); i > 0; --i) {
      const inner = depth > 0 && next() < 0.6 ? wrap(decorations[pick(styles)], inline(depth - 1)) : words();
      parts.push(next() < 0.2 ? ' ' : '', inner);
      if (next() < 0.6) parts.push(' ');
    }
    return parts.join('');
  };
  return Array.from({ length: count }, () => 'H ' + inline(3));
}

const flows = { normal: '', nowrap: 'white-space:nowrap', preWrap: 'white-space:pre-wrap', anywhere: 'overflow-wrap:anywhere', breakAll: 'word-break:break-all' };
const aligns = { start: '', center: 'text-align:center', end: 'text-align:end', justify: 'text-align:justify' };
const directions = { ltr: '', rtl: 'direction:rtl' };
const sizes = {
  auto: '',
  narrow: 'width:50px',
  fraction: 'width:91.7px',
  minContent: 'width:min-content',
  maxContent: 'width:max-content',
  fitContent: 'width:fit-content',
  indent: 'width:110px;text-indent:15px',
  edges: 'width:100px;padding:3px 11px 5px 7px;border:2px solid #244878',
};
const layouts = {
  block: 'display:block;width:130px',
  row: 'display:flex;width:170px',
  columnStart: 'display:flex;flex-direction:column;align-items:flex-start;width:130px',
  cell: 'display:grid;grid-template-columns:auto 1fr;width:170px',
};

/** 내용마다 줄바꿈과 정렬, 크기를 돌려 가며 조건을 만든다. */
export function inlineBoxSamples(contents, trees) {
  const at = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  let turn = 0;
  const sample = (content, flow) => {
    const item = {
      tag: 'div', content, flow, align: at(aligns, turn / 3),
      // 보존한 공백을 오른쪽에서 왼쪽으로 쓰는 문단에 놓는 규칙은 다루지 않는다.
      direction: flow === 'preWrap' ? 'ltr' : at(directions, turn / 7),
      size: at(sizes, turn * 3), layout: at(layouts, turn),
    };
    turn += 1;
    return item;
  };
  // 낱말 안에서도 줄을 나누는 문단에서 공백으로 시작하는 요소의 여백이 줄 끝에 걸리는 규칙과,
  // 여러 요소에 걸친 보존한 공백이 줄 끝에 매달리는 규칙은 다루지 않는다.
  const skipped = (content, flow) => content.endsWith('-spaces') && ['anywhere', 'breakAll'].includes(flow);
  const samples = Object.keys(contents).flatMap(content => Object.keys(flows)
    .filter(flow => !skipped(content, flow)).flatMap(flow => [sample(content, flow), sample(content, flow)]));
  samples.push(...Object.keys(trees).map((content, i) => sample(content, i % 5 ? 'normal' : 'nowrap')));
  return { flows, aligns, directions, sizes, layouts, samples };
}
