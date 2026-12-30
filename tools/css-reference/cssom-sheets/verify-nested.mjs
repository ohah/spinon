// 브라우저에서 대조한 앱의 너비와 중첩 구조, 예외를 각각 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["부모","90px",true,true,true],
  ["연결",true,true,true,"&.start"],
  ["자식","78px",true,true,true],
  ["선언","73px",true,true,true],
  ["대상 해제","90px",true,true,true],
  ["클래스 변경","73px",true,true,true],
  ["그룹",true,true,true,"90px","73px"],
  ["두 단계","57px",true,true,true],
  ["손자 변경","62px",true,true,true],
  ["그룹 삭제",null,null,0,true],
  ["손자 제거","73px",true,true,true],
  ["복귀","90px",true,true,true],
  ["부모 교체","128px",true,true,true],
  ["부모 복귀","73px",true,true,true],
  ["분리 뒤","90px",true,true,true],
  ["삭제",null,true,null,null,true],
  ["복원","128px",true,true,true],
];

const rows=[
  ["중첩 제공",true],
  ["목록",true,true,5,true,null,[1,1,1,4,0]],
  ["참조",true,true,true,null,false],
  ["선택자","&.t","& b","& > i","& > i { }"],
  ["매체",true,true,true,"all",2,true],
  ["손자","& > .a",true,"11px",true],
  ["뒤 선언",true,"height: 4px;",true,"4px","",true],
  ["다른 그룹",true,"(display: block)",true,"test","screen","b"],
  ["형식",1,1,1,1,"[object CSSMediaRule]","[object CSSNestedDeclarations]"],
  ["예외",["IndexSizeError",1],["SyntaxError",12],["IndexSizeError",1],["SyntaxError",12]],
  ["계층",["HierarchyRequestError",3],["HierarchyRequestError",3],["HierarchyRequestError",3],["SyntaxError",12]],
  ["수신자",["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0],["TypeError",0]],
  ["거절 뒤",true,true,true,1,4],
  ["첫 삽입",0,"& > em",true,true,true],
  ["재지정","& small, & > b","& small, & > b { width: 23px; }",true,true],
  ["번호 변환",true,null,null,true,5],
  ["삭제 뒤","aside","aside { width: 23px; }",true],
  ["뒤 선언 변경","height: 7px;",true,""],
  ["전파","& > .a { height: 9px; }",true,true],
  ["선언 삽입",5,true,"44px","10px",true],
  ["선언 비움",true,"",false],
  ["그룹 삽입","section b",2,true,"@media screen {\n  b { color: red; }\n  section b { width: 3px; }\n}"],
  ["부모 삭제",null,true,null,true,null,true],
  ["과거 트리","19px",true,true,true,3],
  ["그룹 분리",null,null,true,null,true],
  ["자식 삭제",null,null,true,1],
  ["원문 재대입",null,true,"blue","red"],
  ["복원",1],
];

const edges=[
  ["그룹 종류",true,"card (width > 50px)",true,true,".item","demo"],
  ["이름공간","x|p","&.a",true,true],
  ["접두어","& x|b",["SyntaxError",12],2],
  ["문자열","& [title=\"&\"]",true],
  ["시작","main","@starting-style {\n  main { height: 12px; }\n}",true],
  ["변환",["본문","번호"],null,true,true,"&.b"],
  ["변환 중 부모 삭제",null,true,null,"p {\n  & > b { width: 39px; }\n}",0],
  ["시트 교체",0,"& i",null,true,"b"],
  ["복원",1],
];

const browser=verifyApp(dir,checks,'중첩 규칙 누락');
verifySession(browser,'nested.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'nested-edges.js',edges,json('native-edges.json'));
verifySession(browser,'declaration.js',declaration,json('native-declaration.json'));
verifySession(browser,'declaration-edges.js',declarationEdges,json('native-declaration-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('중첩 규칙 앱 17행, 문서 28행과 경계 9행, 기존 다섯 입력 90행 확인');
