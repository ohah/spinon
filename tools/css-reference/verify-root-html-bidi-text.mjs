// 안내판의 방향을 바꾸기 전과 뒤에 막대와 점, 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-bidi-text', [], { folder: 'c17', texts: true, scene: 'h1,article,p,i', monospace: true, rules: [], tables: {} });
