// 배송 단계를 바꾸기 전과 뒤에 제목과 글의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-generated-content', [], { folder: 'c12', texts: true, scene: 'h1,section,p,h2,article', monospace: true, rules: [], tables: {} });
