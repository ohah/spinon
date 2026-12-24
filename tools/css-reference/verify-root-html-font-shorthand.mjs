// 안내문의 글꼴과 배경을 줄임 속성으로 바꾸기 전과 후의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-font-shorthand', [], { folder: 'c16', texts: true, scene: 'body *:not(main, span, b)', monospace: true, rules: [], tables: {} });
