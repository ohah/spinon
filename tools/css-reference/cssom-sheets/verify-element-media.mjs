// 앱과 문서의 독립된 브라우저 비교 결과를 입력별로 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

import {rows as nested,edges as nestedEdges} from './nested-rows.mjs';

import {rows as constructed,adoption,media} from './constructed-rows.mjs';

const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["처음","128px","",true,true,true,false,true,true],
  ["인쇄","76px","print",true,true,true,false,true,true],
  ["화면 추가","128px","print, screen",true,true,true,false,true,true],
  ["화면 삭제","76px","print",true,true,true,false,true,true],
  ["인쇄 중 편집","76px","print",true,true,true,false,true,true],
  ["넓은 화면","82px","(min-width: 10px)",true,true,true,false,true,true],
  ["좁은 화면","76px","(max-width: 10px)",true,true,true,false,true,true],
  ["빈 조건","82px","",true,true,true,false,true,true],
  ["비활성 중 변경","76px","print",true,true,true,true,true,true],
  ["활성 뒤 인쇄","76px","print",true,true,true,false,true,true],
  ["화면 복원","82px","print, screen",true,true,true,false,true,true],
  ["클래스 변경","96px","print, screen",true,true,true,false,true,true],
  ["조건 오류","48px","not all",true,true,true,false,true,true],
  ["조건 복귀","96px","all",true,true,true,false,true,true],
  ["클래스 복귀","82px","all",true,true,true,false,true,true],
  ["인쇄 중 복원","76px","print",true,true,true,false,true,true],
  ["조건 비우기","128px","",true,true,true,false,true,true],
  ["정리","128px","",true,true,true,false,true,true],
  ["독립","",true,0,"128px"],
];

const rows=[
  ["요소 매체 제공",true],
  ["초기","PRINT","PRINT","print",true,true,true,false,1],
  ["시트 대입","PRINT","PRINT","screen",true,true,true,false,1],
  ["같은 속성","PRINT","PRINT","print",true,true,true,false,1],
  ["두 조건","print, screen","print, screen","print, screen",true,true,true,false,1],
  ["조건 삭제","print, screen","print, screen","screen",true,true,true,false,1],
  ["조건 추가","print, screen","print, screen","screen, print",true,true,true,false,1],
  ["비활성 중 대입","all","all","all",true,true,true,true,2],
  ["활성","all","all","screen and (min-width: 10px)",true,true,true,false,2],
  ["속성 제거","",null,"",true,true,true,false,2],
  ["없는 속성 제거","",null,"print",true,true,true,false,2],
  ["속성 두 번","Print","Print","print",true,true,true,false,2],
  ["목록 비우기","Print","Print","",true,true,true,false,2],
  ["분리","screen","screen","screen",true,false,false,false,2],
  ["다시 연결","print","print","screen",true,false,false,false,2],
  ["이전 목록","screen, all","print",true,true,1,true],
  ["원문 교체",true,true,"all","print",true,"print"],
  ["공백","",0],
  ["잘못된 조건","not all",1],
];

const edges=[
  ["위치",true,false],
  ["잘못된 호출","TypeError","TypeError"],
  ["재진입","screen, print","print",true],
  ["예외","RangeError","screen","screen"],
  ["복제","screen","print","screen","screen",true],
  ["교체 중 편집",true,true,"all","screen",true],
  ["이름공간 삭제",false,""],
  ["토글","",""],
  ["유지","","print"],
  ["해제",false,""],
];

const browser=verifyApp(dir,checks,'요소 매체 누락');
verifySession(browser,'element-media.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'element-media-edges.js',edges,json('native-edges.json'));
verifySession(browser,'constructed.js',constructed,json('native-constructed.json'));
verifySession(browser,'adoption.js',adoption,json('native-adoption.json'));
verifySession(browser,'media.js',media,json('native-media.json'));
verifySession(browser,'nested.js',nested,json('native-nested.json'));
verifySession(browser,'nested-edges.js',nestedEdges,json('native-nested-edges.json'));
verifySession(browser,'declaration.js',declaration,json('native-declaration.json'));
verifySession(browser,'declaration-edges.js',declarationEdges,json('native-declaration-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('요소 시트의 매체 목록 앱 19행, 문서 29행, 기존 시트와 규칙 195행 확인');
