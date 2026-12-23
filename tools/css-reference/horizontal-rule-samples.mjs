const box = (style, ...children) => '<div style="' + style + '">' + children.join('') + '</div>';

/** `hr`이 놓이는 자리와 스타일을 바꾼 내용 */
export const contents = {
  plain: '<hr>',
  text: 'HH<hr>HHH HH',
  twice: '<hr><hr>HH<hr>',
  blocks: box('margin:0 0 11px', 'HH') + '<hr>' + box('margin:3px 0 0', 'HHH'),
  zeroMargin: 'HH<hr style="margin:0">HH',
  line: 'HH<hr style="border:0;border-top:1px solid #244878">HH',
  thick: '<hr style="border:solid #c9507a;border-width:3px 0 0 9px;height:4px">HH',
  sized: 'HH<hr style="width:40px;height:6px">HH',
  percent: '<hr style="width:50%">HH',
  left: '<hr style="width:33px;margin-left:0">HH',
  right: '<hr style="width:33px;margin:4px 0 4px auto">HH',
  borderBox: '<hr style="box-sizing:border-box;width:44px;height:7px;border-width:2px">HH',
  color: '<hr style="color:#c9507a">' + box('color:#244878', 'HH<hr style="border-color:currentColor">'),
  large: box('font-size:31px;line-height:40px', 'H<hr>H'),
  row: box('display:flex;gap:4px', 'HH<hr>HH'),
  rowGrow: box('display:flex;gap:4px;align-items:center', 'HH<hr style="flex:1;margin:0">HH'),
  rowStretch: box('display:flex', box('height:33px', 'H'), '<hr style="margin:0 5px">', box('', 'HH')),
  column: box('display:flex;flex-direction:column', 'HH<hr>HH', '<hr style="margin:3px 0">'),
  grid: box('display:grid;grid-template-columns:auto auto;gap:3px', '<hr>', box('', 'HH'), '<hr style="margin:0">', box('', 'HH')),
  gridSpan: box('display:grid;grid-template-columns:1fr 1fr', 'H', box('', 'H'), '<hr style="grid-column:1 / -1;margin:2px 0">', box('', 'HH')),
  content: '<hr style="height:auto;border-width:2px">HH',
  children: '<div style="border:2px outset #90dbc7;padding:3px">HH<hr>HH</div>',
};

const aligns = { start: '', center: 'text-align:center', end: 'text-align:end' };
const directions = { ltr: '', rtl: 'direction:rtl' };
const sizes = {
  auto: '', narrow: 'width:70px', minContent: 'width:min-content', maxContent: 'width:max-content', height: 'height:40px;width:110px',
  edges: 'width:100px;padding:3px 11px 5px 7px;border:2px solid #244878', ridge: 'width:120px;border:5px ridge #c9507a',
};
const layouts = {
  block: 'display:block;width:150px',
  row: 'display:flex;width:190px;align-items:flex-start',
  column: 'display:flex;flex-direction:column;align-items:flex-start;width:150px',
  cell: 'display:grid;grid-template-columns:auto 1fr;width:190px',
};

/** 내용마다 정렬과 방향, 크기, 부모 배치를 돌려 가며 조건을 만든다. */
export function horizontalRuleSamples() {
  const at = (table, turn) => Object.keys(table)[Math.floor(turn) % Object.keys(table).length];
  const samples = Object.keys(contents).flatMap((content, i) => Array.from({ length: 14 }, (_, n) => ({
    tag: 'div', content, align: at(aligns, n + i), direction: at(directions, n / 7), size: at(sizes, n), layout: at(layouts, n * 3 + i),
  })));
  return { aligns, directions, sizes, layouts, samples };
}
