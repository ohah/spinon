import { flexTrees } from './flex-tree-samples.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const extra = [
  [0.3, 'letter-spacing', ['2px', '-1px', '.1em', '10%', 'calc(5% + 1px)', 'normal']],
  [0.2, 'word-spacing', ['6px', '-4px', '25%', 'normal']],
  [0.3, 'text-indent', ['14px', '-6px', '20%', 'calc(10% + 3px)', '0']],
  [0.15, 'text-align', ['center', 'end', 'justify']],
  [0.15, 'white-space', ['nowrap', 'pre-line', 'pre']],
];
const flexOuters = ['letter-spacing:1px;width:160px', 'display:flex;width:160px;text-indent:12px',
  'word-spacing:5px;width:150px;text-indent:10%', 'display:flex;flex-direction:column;letter-spacing:-.5px'];
const gridOuters = ['letter-spacing:1px', 'word-spacing:4px', 'text-indent:10%', 'letter-spacing:5%;text-indent:-4px']
  .map(rules => 'display:grid;width:160px;grid-template-columns:auto 1fr;' + rules);
const wrap = outers => (html, i) => '<div style="' + outers[i % outers.length] + '">' + html + '</div>';

/** 글자 간격과 들여쓰기를 넣은 무작위 문서 600개를 만든다. 앞의 절반은 Flex, 뒤의 절반은 Grid가 중심이다. */
export function textSpacingTrees(png, count = 300, flexSeed = 20270101, gridSeed = 20261231) {
  return [
    ...flexTrees(count, png, flexSeed, false, extra).map(wrap(flexOuters)),
    ...gridTrees(count, png, gridSeed, extra).map(wrap(gridOuters)),
  ];
}
