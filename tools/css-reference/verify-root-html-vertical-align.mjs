// 꼬리표와 물의 양을 옮기기 전과 뒤에 글 사이의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-vertical-align', [], { folder: 'c15', texts: true, scene: 'h1,article,p,span', monospace: true, rules: [], tables: {} });
