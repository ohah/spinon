// 앱의 제출 너비와 문서의 선언·선택자 결과를 각각 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows,edges} from './declaration-rows.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';

const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["연결",true,true,"width: 91px;","#box { width: 91px; }"],
  ["추가","91px",true,true,true],
  ["속성 쓰기","82px",true,true,true],
  ["선택자",".other",".other { width: 82px; }",true],
  ["대상 해제","128px",true,true,true],
  ["구문 거절",".other","82px"],
  ["대상 복원","82px",true,true,true],
  ["클래스 변경","96px",true,true,true],
  ["중요도","important","#box, .other { width: 67px !important; }"],
  ["우선 적용","67px",true,true,true],
  ["제거","67px","#box, .other { }",0],
  ["클래스 유지","96px",true,true,true],
  ["선언 대입","74px",true,true,true],
  ["본문 대입","106px",true,true,true],
  ["삭제 뒤",true,null,"body { width: 5px; }",true],
  ["복원","128px",true,true,true],
];

const browser=verifyApp(dir,checks,'규칙 선언 누락');
verifySession(browser,'declaration.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'declaration-edges.js',edges,json('native-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('규칙의 선언과 선택자 앱 16행, 문서 25행과 경계 9행, 기존 세 입력 56행 확인');
