// 화면보다 긴 소식 목록을 바꾸기 전과 뒤의 상자와 글자의 자리를 Chrome에서 재서 기준과 비교한다.
import { verifyBoxes } from './box-baseline-browser.mjs';

verifyBoxes('root-html-page-scroll', [], { folder: 'c13', texts: true, inlines: true, scene: 'header,h1,article,section,h2,p,aside,i', monospace: true, rules: [], tables: {} });
