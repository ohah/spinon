import { flexTrees } from './flex-tree-samples.mjs';
import { gridTrees } from './grid-tree-samples.mjs';

const extra = [[0.3, 'aspect-ratio', ['1', '2', '3 / 2', '1 / 2', 'auto 2', '16 / 9', '.6']]];
// 비율로 높이를 정한 Grid에서 Chrome 159는 두 정렬의 행 간격을 두 번 더한다. 명세와 다르므로 뺀다.
const doubled = /style="[^"]*aspect-ratio[^"]*align-content:space-(evenly|around)/;
const flexOuters = ['display:flex;width:160px', 'display:flex;flex-wrap:wrap;height:120px',
  'display:flex;flex-direction:column'];
const gridOuter = 'display:grid;width:160px;grid-template-columns:auto 1fr';
const wrap = (style, html) => '<div style="' + style + '">' + html + '</div>';

/** 비율을 넣은 무작위 문서 600개를 만든다. 앞의 절반은 Flex, 뒤의 절반은 Grid 안에 놓는다. */
export function ratioTrees(png) {
  return [
    ...flexTrees(300, png, 20261226, false, extra).map((html, i) => wrap(flexOuters[i % flexOuters.length], html)),
    ...gridTrees(330, png, 20261227, extra).filter(html => !doubled.test(html)).slice(0, 300)
      .map(html => wrap(gridOuter, html)),
  ];
}
