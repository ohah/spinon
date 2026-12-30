// 앱의 제출 너비와 문서의 선언·선택자 결과를 각각 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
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

const rows=[
  ["선언 제공",true],
  ["연결",true,true,true,"[object CSSStyleDeclaration]",true,null],
  ["열거","width: 20px; height: 10px;",2,"width","height","",["width","height"],"20px","10px"],
  ["대입","p { width: 30px; height: 10px; }",true,true,true,true],
  ["중요","important","47px","width: 47px !important; height: 10px;","p { width: 47px !important; height: 10px; }"],
  ["거절","width: 47px !important; height: 10px;","p { width: 47px !important; height: 10px; }"],
  ["덮기","","6px","10px","","width: 6px;"],
  ["목록","height: 16px; width: 25px !important;",2,"height","width","p { height: 16px; width: 25px !important; }"],
  ["전달",true,"height: 17px; color: red;","p { height: 17px; color: red; }"],
  ["비움",0,true,"p { }",true],
  ["선택자","p, b","p, b { }",true],
  ["선택자 거절","p, b","p, b { }",true,2],
  ["기호","[title=\"}\"]","color: red;","[title=\"}\"] { color: red; }"],
  ["사용자 속성","33px","33px",1],
  ["수신자",["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0]],
  ["변환",["이름","값","중요"],"[title=\"}\"] { color: red; width: 13px; }","13px"],
  ["앞 추가",true,true,"section > p { color: red; width: 13px; }",true],
  ["꺼진 시트",true,"section > p { color: red; width: 27px; }","27px",true],
  ["삭제",true,null,"h1 { color: red; width: 38px; }",2,true,"b { color: red; }"],
  ["분리",null,true,"span { color: blue; }","b { color: red; }",true],
  ["변환 중 삭제",null,true,"p { width: 55px; height: 10px; }","b { color: red; }"],
  ["변환 중 교체",null,"body { color: red; }","b { color: red; }"],
  ["이름공간","x|a","16px","x|a { width: 16px; }"],
  ["미등록 접두어","x|a",true],
  ["복원",1],
];

const edges=[
  ["초기 중요도","width: 15px !important; height: 14px;","p { width: 15px !important; height: 14px; }","width","height"],
  ["객체 이름","[object CSSStyleDeclaration]","[object CSSStyleDeclaration]","[object CSSStyleDeclaration]"],
  ["중첩","5px","",1,"a {\n  width: 5px;\n  & > b { height: 23px; }\n}"],
  ["부모 선언 변경","height: 12px;","a {\n  height: 12px;\n  & > b { height: 23px; }\n}",true],
  ["부모 비움",0,"h2 {\n  & > b { height: 23px; }\n}","h2"],
  ["괄호","\"}\"","18px","[title=\"{\"]","[title=\"{\"] { --key: \"}\"; width: 18px; }"],
  ["변환 실패","TypeError","TypeError","TypeError",true],
  ["삭제 후 전달",true,"[title=\"{\"] { width: 29px; }",null,true],
  ["삭제 후 첫 읽기","21px","x|p",null],
];

const browser=verifyApp(dir,checks,'규칙 선언 누락');
verifySession(browser,'declaration.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'declaration-edges.js',edges,json('native-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('규칙의 선언과 선택자 앱 16행, 문서 25행과 경계 9행, 기존 세 입력 56행 확인');
