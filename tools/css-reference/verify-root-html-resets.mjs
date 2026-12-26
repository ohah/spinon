// 알림 설정 화면을 바꾸기 전과 뒤의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-resets', [], { folder: 'c04', texts: true, inlines: true, scene: 'h1,ul,li,button,p,h2', monospace: true, rules: [], tables: {} });
