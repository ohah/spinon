// 꼬리표를 보이게 하기 전과 후에 글 사이의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-inline-block', [], { folder: 'c15', texts: true, scene: 'h1,article,p,span,button', monospace: true, rules: [], tables: {} });
