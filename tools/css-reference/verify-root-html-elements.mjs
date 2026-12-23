import { verifyBoxes } from './box-baseline-browser.mjs';
import { elementContents, elementSamples, elementTrees } from './element-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const contents = elementContents();
const trees = Object.fromEntries(elementTrees(png).map((html, i) => ['tree' + i, html]));
const { sizes, layouts, samples } = elementSamples(contents, trees);

verifyBoxes('root-html-elements', samples, {
  folder: 'c04',
  texts: true,
  fonts: true,
  scene: 'body *:not(main)',
  monospace: true,
  rules: [['size', 'sizes']],
  tables: { contents: { ...contents, ...trees }, sizes, layouts },
  peers: Object.fromEntries(Object.keys(layouts).map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
