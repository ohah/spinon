// 오늘의 커피 화면을 바꾸기 전과 뒤의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-inline-relative', [], { folder: 'c12', texts: true, inlines: true, scene: 'h1,article,p,i', monospace: true, rules: [], tables: {} });
