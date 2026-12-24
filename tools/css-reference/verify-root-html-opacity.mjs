// 품절된 상품의 카드를 또렷하게 하기 전과 후의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-opacity', [], { folder: 'c19', texts: true, scene: 'body *:not(main)', monospace: true, rules: [], tables: {} });
