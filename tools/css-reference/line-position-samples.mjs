/**
 * 글자가 픽셀을 꽉 채우도록 크기는 5의 배수로 둔다. X는 글자 상자 전체를, p는 기준선 아래만 칠한다.
 * Chrome은 길이를 1/64px 단위로 버린다. 줄 높이 말고는 이 단위로 나누어떨어지는 길이만 쓴다.
 */
const text = 'XX pX XXX Xp XX XXp X XX pXX';
const span = (style, ...children) => '<span style="' + style + '">' + children.join('') + '</span>';
const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';

export const contents = {
  plain: text,
  sizes: 'XX ' + span('font-size:25px', 'pX XX') + ' XX ' + span('font-size:10px', 'XX pX XXp') + ' Xp XX',
  heights: 'XX ' + span('line-height:31.3px', 'pX') + ' XXX Xp ' + span('line-height:2.13', 'XX XXp') + ' X XX',
  blocks: box('padding-top:.25px', text) + 'XX p' + box('margin:2.625px 0', 'X XXp XX') + 'pX',
  nested: box('padding:1.375px 0 0 2.3125px', box('padding:.4375px 0 0 .34375px;font-size:10px', text)),
  row: box('display:flex;gap:4.375px;align-items:baseline', 'XX', box('font-size:25px', 'pX'), box('padding-top:3.6875px', 'XXp XX')),
  center: box('display:flex;height:61.5px;align-items:center;justify-content:center', 'Xp', box('font-size:10px', 'XX p')),
  grid: box('display:grid;grid-template-columns:1fr 1fr;gap:1.3125px;align-items:end', box('', 'XX pX'), box('font-size:10px', 'XXp XX XX')),
  button: box('display:flex', '<button style="border:0;padding:1.1875px 3px;font-family:inherit;font-size:inherit;line-height:inherit">XX pX</button>'),
};
export const heights = {
  small: 'line-height:1.13', body: 'line-height:1.5', odd: 'line-height:1.37', wide: 'line-height:1.62',
  length: 'line-height:20.7px', percent: 'line-height:139%', em: 'line-height:1.29em', tight: 'line-height:.83', whole: 'line-height:24px',
};
export const sizes = { small: 'font-size:10px', body: 'font-size:15px', large: 'font-size:20px' };
export const places = {
  whole: 'width:150px', quarter: 'width:120px;padding:.25px 0 0 .25px', half: 'width:135px;padding:.5px 0 0 .5px',
  most: 'width:101px;padding:3.75px 0 0 6.75px',
};
export const aligns = { start: '', center: 'text-align:center' };

const combinations = (...tables) => tables.reduce((rows, table) =>
  rows.flatMap(row => Object.keys(table).map(name => [...row, name])), [[]]);

export const samples = combinations(contents, heights, sizes, places)
  .map(([content, height, size, place], i) => ({ content, height, size, place, align: i % 3 ? 'start' : 'center' }));
export const tables = { contents, heights, sizes, places, aligns };
export const card = ({ content, height, size, place, align }) => [
  ["font-family:Ahem,'Noto Sans KR'", heights[height], sizes[size], places[place], aligns[align]].filter(Boolean).join(';'),
  contents[content],
];
