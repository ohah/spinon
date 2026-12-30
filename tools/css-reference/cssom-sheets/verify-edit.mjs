// 규칙을 편집한 뒤의 계산 너비, 복구와 오류의 순서를 고정한다.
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

const rows=[
  ["편집 제공",true],
  ["기본값",false,false,false,1,1],
  ["사이",1,3,true,true,true,"#a, b","#a, b { color: red; width: 18px; }",true],
  ["기본 번호",0,"a { }",true,true,true,true],
  ["오류 순서",["IndexSizeError",1],["IndexSizeError",1],["SyntaxError",12],["SyntaxError",12],["SyntaxError",12],["SyntaxError",12]],
  ["인수",["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0]],
  ["원자성",4,true,true,true],
  ["변환",["문자","번호"],1,true,"small"],
  ["삭제",true,true,true,true],
  ["과거 규칙",null,null,"#a, b { color: red; width: 18px; }","#a, b",true,true],
  ["블록",3,4,true,4],
  ["중괄호","[title=\"}\"]","[title=\"}\"] { width: 4px; }",5],
  ["복제 직전","p{width:20px} b{height:2px}",1,true],
  ["시트 끄기",true,true,false,true],
  ["요소로 켜기",false,false,true,true],
  ["복제",true,true,2,"p { width: 20px; }","p{width:20px} b{height:2px}"],
  ["같은 원문",null,true,false,true,2,true],
  ["과거 시트",0,"em",2],
  ["과거 시트 삭제",null,5,true,true],
  ["분리",null,null,3],
  ["재연결",true,2,true],
  ["변환 중 교체",0,null,3,1,"div"],
  ["이름공간 삭제 거절",10,["InvalidStateError",11],true,2],
  ["이름공간 삽입 거절",["InvalidStateError",11],["HierarchyRequestError",3],["SyntaxError",12]],
  ["이름공간만 남은 시트",true,null,0],
  ["복원",1],
];

const browser=verifyApp(dir,checks,'규칙 편집 누락');
verifySession(browser,'edit.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',[
  ['번호 변환 중 삭제',true,null,1],
  ['번호 변환 중 추가',true,'a',2],
  ['삽입 중 삭제',1,2,'i',null],
  ['삭제 중 삽입',null,2,'u','i'],
],json('native-reentry.json'));
console.log('규칙 편집 앱 15행과 변경 전 화면 9개, 편집 26행, 연결 수명 26행과 변환 중 편집 4행 확인');
