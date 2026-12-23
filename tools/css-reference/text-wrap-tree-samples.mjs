import { flexTrees } from './flex-tree-samples.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const extra = [
  [0.3, 'overflow-wrap', ['anywhere', 'break-word', 'normal']],
  [0.3, 'word-break', ['keep-all', 'break-all', 'normal']],
  [0.4, 'white-space', ['pre-wrap', 'break-spaces', 'normal', 'nowrap', 'pre-line']],
  [0.1, 'text-align', ['center', 'end']],
];
const flexOuters = ['overflow-wrap:anywhere;width:160px', 'display:flex;width:90px;overflow-wrap:break-word',
  'white-space:pre-wrap;width:120px', 'display:flex;flex-direction:column;word-break:break-all;width:70px'];
const gridOuters = ['overflow-wrap:anywhere', 'white-space:break-spaces', 'word-break:break-all', 'overflow-wrap:break-word']
  .map((rules, i) => 'display:grid;width:' + [160, 100, 80, 60][i] + 'px;grid-template-columns:auto 1fr;' + rules);
const wrap = outers => (html, i) => '<div style="' + outers[i % outers.length] + '">' + html + '</div>';

/** 줄바꿈 속성을 넣은 무작위 문서 600개를 만든다. 앞의 절반은 Flex, 뒤의 절반은 Grid가 중심이다. */
export function textWrapTrees(png, count = 300, flexSeed = 20270102, gridSeed = 20270103) {
  return [
    ...flexTrees(count, png, flexSeed, false, extra).map(wrap(flexOuters)),
    ...gridTrees(count, png, gridSeed, extra).map(wrap(gridOuters)),
  ];
}
