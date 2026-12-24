// 고른 요금제를 바꾸기 전과 뒤의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-outline', [], { folder: 'c22', texts: true, inlines: true, scene: 'h1,article,section,p,div,aside', monospace: true, rules: [], tables: {} });
