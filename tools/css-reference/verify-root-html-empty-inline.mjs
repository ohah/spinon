// 구간과 막대를 늘이기 전과 뒤에 글이 없는 요소와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-empty-inline', [], { folder: 'c15', texts: true, scene: 'h1,article,p', monospace: true, rules: [], tables: {} });
