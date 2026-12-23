import { flexTrees } from './flex-tree-samples.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const extra = [
  [0.35, 'text-align', ['center', 'right', 'end', 'justify', 'left', 'start']],
  [0.15, 'white-space', ['nowrap', 'pre-line', 'pre']],
];
const flexOuters = ['text-align:center;width:160px', 'display:flex;width:160px;text-align:end',
  'text-align:right;width:150px;white-space:nowrap', 'display:flex;flex-direction:column;text-align:justify'];
const gridOuters = ['center', 'end', 'justify', 'right']
  .map(align => 'display:grid;width:160px;grid-template-columns:auto 1fr;text-align:' + align);
const wrap = outers => (html, i) => '<div style="' + outers[i % outers.length] + '">' + html + '</div>';

/** 글자 정렬을 넣은 무작위 문서 600개를 만든다. 앞의 절반은 Flex, 뒤의 절반은 Grid가 중심이다. */
export function textAlignTrees(png, count = 300, flexSeed = 20261228, gridSeed = 20261229) {
  return [
    ...flexTrees(count, png, flexSeed, false, extra).map(wrap(flexOuters)),
    ...gridTrees(count, png, gridSeed, extra).map(wrap(gridOuters)),
  ];
}
