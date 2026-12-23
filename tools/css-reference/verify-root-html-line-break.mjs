import { verifyBoxes } from './box-baseline-browser.mjs';
import { contents, lineBreakSamples, lineBreakTrees } from './line-break-element-samples.mjs';

const trees = Object.fromEntries(lineBreakTrees().map((html, i) => ['tree' + i, html]));
const { flows, aligns, directions, sizes, layouts, samples } = lineBreakSamples(trees);

verifyBoxes('root-html-line-break', samples, {
  folder: 'c15',
  texts: true,
  inlines: true,
  scene: 'body *:not(main)',
  monospace: true,
  rules: [['flow', 'flows'], ['align', 'aligns'], ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents: { ...contents, ...trees }, flows, aligns, directions, sizes, layouts },
  peers: Object.fromEntries(Object.keys(layouts).map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
