import { generator } from './flex-tree-samples.mjs';

// 선을 긋는 요소를 겹친 깊이마다 클래스로 나눈다. 깊이마다 색이 달라서 서로 가려진 선도 따로 비교한다.
const wrap = (style, depth, ...children) =>
  '<span class="d' + depth + '" style="' + style + '">' + children.join('') + '</span>';

/** 요소에 지정하는 선의 모양 */
export const decorations = {
  under: 'text-decoration:underline',
  over: 'text-decoration:overline',
  through: 'text-decoration:line-through',
  all: 'text-decoration:underline overline line-through',
  double: 'text-decoration:underline double',
  doubleAll: 'text-decoration:underline overline line-through double',
  thick: 'text-decoration:underline line-through 5px',
  fraction: 'text-decoration:overline underline 2.6px',
  thin: 'text-decoration:underline line-through .3px',
  percent: 'text-decoration:underline 25%',
  font: 'text-decoration:underline line-through from-font',
  large: 'font-size:29px;text-decoration:underline line-through',
  small: 'font-size:11px;text-decoration:underline overline',
  spaced: 'letter-spacing:3px;word-spacing:5px;text-decoration:underline',
  padded: 'margin:0 4px;padding:0 6px;background-color:#ffad52;text-decoration:underline',
  slanted: 'font-style:italic;text-decoration:underline',
  heavy: 'font-weight:700;text-decoration:underline overline',
};
const names = Object.keys(decorations);

/** 선이 지나가는 글자와 요소의 구조를 바꾼 내용을 이름표로 만든다. */
export function decorationContents() {
  const contents = {};
  for (const [i, name] of names.entries()) {
    const one = (...children) => wrap(decorations[name], 0, ...children);
    const two = (...children) => wrap(decorations[names[(i + 3) % names.length]], 1, ...children);
    const third = (...children) => wrap(decorations[names[(i + 7) % names.length]], 2, ...children);
    const block = (tag, ...children) =>
      '<' + tag + ' class="d0" style="' + decorations[name] + '">' + children.join('') + '</' + tag + '>';
    Object.assign(contents, Object.fromEntries(Object.entries({
      words: 'ag ' + one('gypsy jug') + ' pq ' + one('typing') + '.',
      wrapped: 'pq ' + one('quickly jumping gypsy dog') + ' ag',
      spaces: 'ag' + one(' pq  gy ') + 'jj<u class="d0"></u>' + one(' ') + 'y' + one('g '),
      nested: one('ag ' + two('pq ' + third('gy') + ' jp') + ' yy'),
      sizes: one('ag <span style="font-size:27px">gy</span> pq <span style="font-size:11px">jpgy</span> y'),
      canceled: one('ag <span style="text-decoration:none">gy</span> pq'),
      korean: '한글 ' + one('밑줄과 gyp 문장,') + ' ' + one('漢字と、カ'),
      marks: one('a/b_c g\\j ffi [q]; Çġ'),
      block: block('div', 'ag gyp', '<p style="margin:3px 0;font-size:22px">jpgy ', two('qy'), '</p>', 'pq'),
      outer: block('div', '<div style="padding:2.3125px 0 0 1.59375px"><div style="font-size:12px">pages ', two('gyp'), '</div></div>'),
      row: '<div class="d0" style="display:flex;gap:5px;' + decorations[name] + '">ag<div>gyp</div><p style="margin:0">jq '
        + two('py') + '</p></div>',
      grid: '<div class="d0" style="display:grid;grid-template-columns:auto 1fr;gap:4px;' + decorations[name]
        + '"><div>gyp</div><p style="margin:0">jq</p></div>',
    }).map(([key, html]) => [name + '-' + key, html])));
  }
  const button = '<button style="border:0;padding:0;font-family:inherit;font-size:inherit;line-height:inherit">';
  return {
    ...contents,
    tags: 'ag <u class="d0">gyp</u> <s class="d0">jqy</s> <ins class="d0">pages</ins> <del class="d0">typing <u class="d1">gyp</u></del>',
    tagsStyled: '<u class="d0" style="text-decoration-style:double">gyp</u> <u class="d0" style="text-decoration-thickness:4px">jq</u>'
      + ' <s class="d0" style="text-decoration:none">gyp</s> <strike class="d0">jqy</strike>',
    button: '<div class="d0" style="display:flex;text-decoration:underline">' + button + 'gyp</button><p style="margin:0">jq</p></div>',
    buttonInside: '<div style="display:flex">' + button + 'ag <u class="d0">gyp</u></button></div>',
    preserved: '<pre class="d0" style="margin:0;font-family:inherit;text-decoration:underline">ag  gyp  \n\n  jq \n</pre>',
  };
}

/** 선을 긋는 요소의 안과 끝에서 `br`로 줄을 바꾼 내용 */
export function brokenContents() {
  return Object.fromEntries(names.flatMap((name, i) => {
    const one = (...children) => wrap(decorations[name], 0, ...children);
    const two = (...children) => wrap(decorations[names[(i + 5) % names.length]], 1, ...children);
    return [
      [name + '-broken', 'ag ' + one('gypsy <br> jug' + two('py<br>') + 'gy<br>') + 'pq'],
      [name + '-emptyLine', one('<br>ag' + two(' <br><br>gyp ') + '<br> ') + 'jq'],
    ];
  }));
}

/** 선을 긋는 요소를 아무렇게나 겹친 문단을 만든다. */
export function decorationTrees(count = 400, seed = 20270111) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const letters = 'aegjpqyfQ,;'.split('');
  const word = () => next() < 0.12 ? pick(['밑줄', '한글', '漢字'])
    : Array.from({ length: 1 + Math.floor(next() * 6) }, () => pick(letters)).join('');
  const words = () => Array.from({ length: 1 + Math.floor(next() * 3) }, word).join(' ');
  const inline = depth => {
    const parts = [];
    for (let i = 1 + Math.floor(next() * 2.6); i > 0; --i) {
      const inner = depth < 3 && next() < 0.6 ? wrap(decorations[pick(names)], depth, inline(depth + 1)) : words();
      parts.push(inner, next() < 0.6 ? ' ' : '');
    }
    return parts.join('');
  };
  return Array.from({ length: count }, () => 'ag ' + inline(0));
}

const flows = { normal: '', nowrap: 'white-space:nowrap', preWrap: 'white-space:pre-wrap', breakAll: 'word-break:break-all' };
const aligns = { start: '', center: 'text-align:center', end: 'text-align:end', justify: 'text-align:justify' };
const directions = { ltr: '', rtl: 'direction:rtl' };
const fonts = {
  body: "font-family:Roboto,'Noto Sans KR';font-size:16px;line-height:24px",
  text: "font-family:Roboto,'Noto Sans KR';font-size:18.5px;line-height:1.37",
  title: "font-family:Roboto,'Noto Sans KR';font-size:23px;line-height:1.2",
  note: "font-family:Roboto,'Noto Sans KR';font-size:13px;line-height:1.5",
  huge: "font-family:Roboto,'Noto Sans KR';font-size:37px;line-height:44px",
  blocks: "font-family:Ahem,'Noto Sans KR';font-size:15px;line-height:21px",
};
const sizes = {
  wide: 'width:280px',
  narrow: 'width:91px',
  shifted: 'width:171.25px;padding:3.375px 0 0 5.6875px',
  half: 'width:140px;padding:.5px 0 0 .5px;text-indent:7.5px',
};

/**
 * 내용마다 글꼴과 줄바꿈, 정렬, 크기를 돌려 가며 조건을 만든다. 다음 조합은 선이 아니라 글자의 모양과
 * 배치가 달라서 뺀다. 굵은 글꼴이 없는 Ahem은 획을 넓히는 너비가 다르고, 오른쪽에서 시작하는 문단은
 * 보존한 공백을 놓는 자리가 다르다.
 */
export function decorationSamples(contents, trees, broken) {
  const at = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  let turn = 0;
  const all = { ...contents, ...trees, ...broken };
  const bold = content => all[content].includes('font-weight:700');
  const sample = content => {
    const font = at(fonts, turn) === 'blocks' && bold(content) ? 'text' : at(fonts, turn);
    // 여러 요소에 걸친 공백이 줄 끝에 매달리는 규칙은 다루지 않는다.
    const flow = at(flows, turn / 2) === 'preWrap' && content.endsWith('-nested') ? 'normal' : at(flows, turn / 2);
    const item = {
      content, font, flow: font === 'huge' && flow === 'nowrap' ? 'normal' : flow, align: at(aligns, turn / 3),
      direction: flow === 'preWrap' ? 'ltr' : at(directions, turn / 5), size: at(sizes, turn / 7 + turn),
    };
    turn += 1;
    return item;
  };
  // 긴 문단은 화면의 칸을 넘지 않게 글자를 키우거나 폭을 좁히지 않는다.
  const texts = Object.keys(fonts).filter(name => name !== 'huge');
  const widths = Object.keys(sizes).filter(name => name !== 'narrow');
  const tree = (content, i) => ({
    ...sample(content), font: bold(content) ? 'text' : texts[i % texts.length], flow: i % 4 ? 'normal' : 'breakAll',
    size: widths[Math.floor(i / 5) % widths.length],
    // 오른쪽에서 시작하는 문단에서 문장 부호가 요소의 끝에 오면 Chrome은 요소를 둘로 나누고 두 번째
    // 조각의 밑줄을 다른 높이에 긋는다.
    .../[,;]/.test(all[content]) ? { direction: 'ltr' } : {},
  });
  const samples = Object.keys(contents).flatMap(content => Array.from({ length: 5 }, () => sample(content)));
  samples.push(...Object.keys(trees).map(tree));
  samples.push(...Object.keys(broken).flatMap(content => Array.from({ length: 5 }, () => sample(content))));
  return { flows, aligns, directions, fonts, sizes, samples };
}
