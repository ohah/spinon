// 주문 내역 화면을 바꾸기 전과 뒤의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-sticky', [], { folder: 'c12', texts: true, inlines: true, scene: 'header,h1,h2,section,article,p,i,ul,li,footer', monospace: true, rules: [], tables: {} });
