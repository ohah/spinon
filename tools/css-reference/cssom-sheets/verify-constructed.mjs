// 앱과 문서의 독립된 브라우저 비교 결과를 입력별로 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

import {rows as nested,edges as nestedEdges} from './nested-rows.mjs';

const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["생성",null,null,null,null,true,0,true],
  ["선언",true,"67px","45px",true],
  ["자식","50px",false,true,true],
  ["즉시",true,true,1,"29px","변환 반환"],
  ["해결",true,"변환 반환 해결",null,true,null],
  ["이전 규칙","20px","29px",true,true],
  ["요소 시트","거부","NotAllowedError"],
  ["인수 누락","거부","TypeError"],
  ["기호","거부","TypeError"],
  ["수신자","거부","TypeError"],
  ["변환 중단","거부","RangeError"],
  ["거부 뒤",true,1,true,true],
  ["연속",true,"a","b",true,true,null],
  ["연결 전","128px",0,true,true,true],
  ["연결","88px",1,true,true,true],
  ["뒤에 추가","61px",2,true,true,true],
  ["역순","88px",2,true,true,true],
  ["중복","61px",3,true,true,true],
  ["중복 정지","88px",3,true,true,true],
  ["선언 변경","81px",3,true,true,true],
  ["비동기 복원","77px",3,true,true,true],
  ["클래스 변경","71px",3,true,true,true],
  ["중첩 수정","64px",3,true,true,true],
  ["클래스 복귀","77px",3,true,true,true],
  ["중복 해제","77px",2,true,true,true],
  ["가운데 제거","61px",1,true,true,true],
  ["전체 해제","128px",0,true,true,true],
  ["인쇄","128px",1,true,true,true],
  ["화면","54px",1,true,true,true],
  ["빈 시트","128px",1,true,true,true],
  ["분리",null,0,true,true,true],
];

const rows=[
  ["생성 제공",true],
  ["형식",true,true,0,1,1,"[object CSSStyleSheet]"],
  ["초기",null,null,null,null,null,"text/css",false],
  ["목록",true,true,true,0,true],
  ["교체",true,true,2,"p","12px","all"],
  ["참조",true,null,true,true,true],
  ["정지",true,1,3,true,true],
  ["수정",true,true,true,2],
  ["같은 본문",true,2,false,false,true],
  ["이전 참조",false,false,true,false,true,false],
  ["이전 수정","81px","& > div","12px","&.blue"],
  ["비우기",0,false,true],
  ["구문 복원",2,["b { width: 17px; }","a { color: red; }"]],
  ["오류",["TypeError",0],["TypeError",0],["TypeError",0],true],
  ["요소 시트",["NotAllowedError",0],["TypeError",0],["TypeError",0],1],
  ["가져오기",1,"i",["SyntaxError",12],1],
  ["가져오기 위치",["SyntaxError",12],["IndexSizeError",1]],
  ["옵션",true,true,false,["TypeError",0]],
  ["호출",["TypeError",0],["TypeError",0],["TypeError",0]],
  ["재진입",["호출","q"],"b",1],
  ["변환 중단",["RangeError",0],true],
  ["비동기 교체",true,1,"section","31px",false],
  ["문서 보존",true,true,"17px",0],
];

const adoption=[
  ["목록",true,true,0,true,true],
  ["대입",null,"aba",true],
  ["별도 목록",true,false,"0,1,2",true],
  ["중간 삭제",false,"aba",true],
  ["끝 삭제",true,"ab",true],
  ["범위 밖 삭제",false,"ab",true],
  ["길이 늘림",false,"ab",true],
  ["건너뜀",false,"ab",true],
  ["끝 교체",true,"ac",true],
  ["추가",3,"acb",true],
  ["앞에 삽입",4,"aacb",true],
  ["중간 교체","ac","abcab",true],
  ["앞에서 빼기","a","bcab",true],
  ["역순",true,"bacb",true],
  ["번호로 교체",true,"aacb",true],
  ["쓰기 금지",false,"aacb",true],
  ["잘못된 원소",["TypeError",0],"aacb",true],
  ["기존 시트",["NotAllowedError",0],"aacb",true],
  ["길이 줄임",true,"a",true],
  ["길이 오류",["RangeError",0],"a",true],
  ["반복",null,"acb",true],
  ["반복 아님",["TypeError",0],"acb",true],
  ["변환 실패",["TypeError",0],"acb",true],
  ["적용 실패",["NotAllowedError",0],"c",true],
  ["자기 대입",null,"ab",true],
  ["마지막 제거","b","a",true],
  ["확장 금지",false,"a",true],
  ["비우기",null,"",true],
];

const media=[
  ["옵션 순서",["alternate","disabled","media"],null,false,true,true,"[object MediaList]"],
  ["목록","screen, print, screen","screen, print, screen",3,"screen","print",null,true,["screen","print","screen"]],
  ["함수",1,1,1,["TypeError",0],["TypeError",0],["TypeError",0]],
  ["목록 전달",false,"screen, print, screen"],
  ["중복","screen, print, screen"],
  ["여러 항목","screen, print, screen"],
  ["추가","screen, print, screen, (min-width: 200px)","screen, print, screen"],
  ["삭제","성공","print, (min-width: 200px)"],
  ["없음",["NotFoundError",8],"성공","print, (min-width: 200px)"],
  ["구문","not screen, not all, (orientation: landscape)",3,"(orientation: landscape)"],
  ["전달","screen",true],
  ["널","",0,"null"],
  ["빈 입력","",0,"성공"],
  ["잘못된 옵션",["TypeError",0],"성공","성공"],
  ["조건",true,"print","print"],
  ["목록 수정","print, screen","print, screen"],
  ["그룹 대입","all","all",true],
];

const browser=verifyApp(dir,checks,'생성 시트 누락');
verifySession(browser,'constructed.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'adoption.js',adoption,json('native-adoption.json'));
verifySession(browser,'media.js',media,json('native-media.json'));
verifySession(browser,'nested.js',nested,json('native-nested.json'));
verifySession(browser,'nested-edges.js',nestedEdges,json('native-nested-edges.json'));
verifySession(browser,'declaration.js',declaration,json('native-declaration.json'));
verifySession(browser,'declaration-edges.js',declarationEdges,json('native-declaration-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('생성 시트 앱 31행, 교체·목록·매체 68행, 모바일 용량 거절, 기존 일곱 입력 127행 확인');
