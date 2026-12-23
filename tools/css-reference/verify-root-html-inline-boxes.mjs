import { verifyBoxes } from './box-baseline-browser.mjs';
import { inlineBoxContents, inlineBoxSamples, inlineBoxTrees } from './inline-box-samples.mjs';

const contents = inlineBoxContents();
const trees = Object.fromEntries(inlineBoxTrees().map((html, i) => ['tree' + i, html]));
const { flows, aligns, directions, sizes, layouts, samples } = inlineBoxSamples(contents, trees);

verifyBoxes('root-html-inline-boxes', samples, {
  folder: 'c15',
  texts: true,
  inlines: true,
  scene: 'body *:not(main)',
  monospace: true,
  rules: [['flow', 'flows'], ['align', 'aligns'], ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents: { ...contents, ...trees }, flows, aligns, directions, sizes, layouts },
  peers: Object.fromEntries(Object.keys(layouts).map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
