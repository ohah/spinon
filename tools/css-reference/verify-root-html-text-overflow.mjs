// 목록을 좁히기 전과 뒤에 제목과 표시의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-text-overflow', [], { folder: 'c16', texts: true, scene: 'h1,article,section,p,i,b', monospace: true, rules: [], tables: {} });
