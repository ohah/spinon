// 날짜와 번호의 줄바꿈을 바꾸기 전과 뒤에 상자와 글의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-inline-white-space', [], { folder: 'c15', texts: true, scene: 'h1,article,p', monospace: true, rules: [], tables: {} });
