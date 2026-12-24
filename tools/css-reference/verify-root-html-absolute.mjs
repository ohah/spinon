// 정렬 메뉴를 펼치기 전과 후의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-absolute', [], { folder: 'c12', texts: true, scene: 'body *:not(main):not(li)', monospace: true, rules: [], tables: {} });
