// 글의 방향을 바꾸기 전과 후의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-logical-properties', [], { folder: 'c07', texts: true, scene: 'body *:not(main)', monospace: true, rules: [], tables: {} });
