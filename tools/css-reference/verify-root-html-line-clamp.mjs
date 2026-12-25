// 소식을 펼치기 전과 뒤에 제목과 글의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-line-clamp', [], { folder: 'c16', texts: true, scene: 'h1,article,h2,p,section', monospace: true, rules: [], tables: {} });
