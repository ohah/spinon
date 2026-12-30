// 규칙을 편집한 뒤의 계산 너비, 복구와 오류의 순서를 고정한다.
import {rows,reentry} from './edit-rows.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["처음","128px",true,true,true],
  ["추가",true,true,true,"#box","#box { width: 93px; }",true,true],
  ["추가 뒤","93px",true,true,true],
  ["중간",true,true],
  ["같은 우선순위","93px",true,true,true],
  ["기본 번호",0,true,true],
  ["앞 삭제",true,null,"#box { width: 78px; }",true],
  ["예외",["SyntaxError",12],["IndexSizeError",1],["IndexSizeError",1],["SyntaxError",12]],
  ["거절 뒤",true,true,true,true],
  ["뒤 삭제",null,"#box { width: 93px; }",null,true],
  ["삭제 뒤","87px",true,true,true],
  ["클래스 변경","96px",true,true,true],
  ["클래스 복원","87px",true,true,true],
  ["복원",true,true,null,true],
  ["마지막","128px",true,true,true],
];

const browser=verifyApp(dir,checks,'규칙 편집 누락');
verifySession(browser,'edit.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('규칙 편집 앱 15행과 변경 전 화면 9개, 편집 26행, 연결 수명 26행과 변환 중 편집 4행 확인');
