import { verifyBoxes } from './box-baseline-browser.mjs';
import { contents, horizontalRuleSamples } from './horizontal-rule-samples.mjs';

const { samples, ...tables } = horizontalRuleSamples();

verifyBoxes('root-html-border-shapes', samples, {
  folder: 'c22',
  texts: true,
  scene: 'body *:not(main)',
  monospace: true,
  rules: [['align', 'aligns'], ['direction', 'directions'], ['size', 'sizes']],
  tables: { contents, ...tables },
  peers: Object.fromEntries(Object.keys(tables.layouts).map(name => [name, { style: 'width:20px;height:20px', text: '' }])),
});
