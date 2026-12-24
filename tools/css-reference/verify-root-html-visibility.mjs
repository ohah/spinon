// 숨긴 상자를 보이게 하기 전과 후의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-visibility', [], { folder: 'c08', texts: true, scene: 'body *:not(main, mark)', monospace: true, rules: [], tables: {} });
