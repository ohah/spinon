// 앱과 문서의 독립된 브라우저 비교 결과를 입력별로 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

import {rows as nested,edges as nestedEdges} from './nested-rows.mjs';

import {rows as constructed,adoption,media} from './constructed-rows.mjs';

import {rows as elementMedia,edges as elementEdges} from './element-media-rows.mjs';

const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["조건","panel (min-width: 200px)","panel","(min-width: 200px)","panel","(min-width: 200px)",true],
  ["쓰기",false,false,false,false],
  ["범위",".page",".stop",true,"#box"],
  ["범위 자식",".page",".stop","17px",false],
  ["이전 범위",".page",".stop",null,true],
  ["연결 전","128px",true,true,"panel","(min-width: 200px)"],
  ["연결","76px",true,true,"panel","(min-width: 200px)"],
  ["기록 편집","other","(max-width: 1px)","panel (min-width: 200px)",true],
  ["선언 편집","63px",true,true,"panel","(min-width: 200px)"],
  ["축소","128px",true,true,"panel","(min-width: 200px)"],
  ["확대","63px",true,true,"panel","(min-width: 200px)"],
  ["클래스 변경","50px",true,true,"panel","(min-width: 200px)"],
  ["복원","63px",true,true,"panel","(min-width: 200px)"],
  ["삭제","128px",true,true,"panel","(min-width: 200px)"],
  ["이전 컨테이너",null,"other",true],
  ["정리",0,0],
];

const rows=[
  ["세부 조회 제공",true],
  ["단일","card (width > 10px)","card","(width > 10px)","card","(width > 10px)"],
  ["목록",true,true,true,1,["name","query"],false,true],
  ["목록 쓰기",false,false,"TypeError"],
  ["항목 쓰기",true,"edited","(height < 1px)","card","(width > 10px)","card (width > 10px)",1],
  ["경계",".outer",".bottom",".item",true],
  ["containerName",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["containerQuery",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["conditions",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["start",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["end",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["conditionText",true,true,"function","undefined","TypeError",false,"TypeError"],
  ["자식 변경",".outer",".bottom",true,true,"82px"],
  ["제거",null,true,"card","card (width > 10px)","edited"],
  ["이름 생략","(width < 2px)","","(width < 2px)",[["","(width < 2px)"]]],
  ["이름","root (min-width: 20px) and (max-height: 100px)","root","(min-width: 20px) and (max-height: 100px)",[["root","(min-width: 20px) and (max-height: 100px)"]]],
  ["이스케이프","c\\)ard (min-width: 1px)","c\\)ard","(min-width: 1px)",[["c)ard","(min-width: 1px)"]]],
  ["여러 조건","a (width > 50px), b (height > 200px)","","",[["a","(width > 50px)"],["b","(height > 200px)"]]],
  ["스타일","root style(--main: red)","root","style(--main: red)",[["root","style(--main: red)"]]],
  ["생략",null,null],
  ["끝",null,".last"],
  ["시작",".a, .b",null],
  ["양쪽",":is(.a, .b)",".last, .divider"],
  ["괄호","[title=\") to (\"]",".end"],
  ["이전 경계",".outer",".bottom",null,true],
  ["지원","(display: grid)",false,true,"TypeError"],
  ["중첩","inner (width > 10px)",false,true,"TypeError"],
  ["매체","print",false,true,"TypeError"],
  ["중첩 이름","inner","(width > 10px)","inner",true],
];

const edges=[
  ["삽입",null,".stop","","",[["c)ard","(width > 50px)"],["","(height < 3px)"]]],
  ["객체",true,true,true,true],
  ["end","TypeError"],
  ["conditions","TypeError"],
  ["containerName","TypeError"],
  ["conditionText","TypeError"],
  ["실패","SyntaxError","SyntaxError",1,true,true,"c\\)ard (width > 50px), (height < 3px)"],
  ["분리",null,".stop",true,null,"zzz"],
  ["조건 생략","named","named","",[["named",""]]],
  ["식별자","\\31 23 (width > 1px)","\\31 23","(width > 1px)",[["123","(width > 1px)"]]],
  ["한글","영역 (width > 2px)","영역","(width > 2px)",[["영역","(width > 2px)"]]],
];

const container=[
  ["기준 상자 선언 유지",true],
  ["축소","panel","inline-size","","180px",""],
  ["확대","panel","inline-size","","220px",""],
  ["그룹",true,"panel (min-width: 200px)","76px"],
  ["우선순위","panel detail","size","important","220px",""],
  ["거부","panel detail","size","important","220px",""],
  ["이름 제거","panel detail"],
  ["제거 뒤","","size","important","220px",""],
  ["인라인","card","inline-size","","30px","10cqw"],
  ["인라인 편집","card","inline-size","","60px","10cqw"],
  ["교체","box","size","","100px","1cqh"],
];

const browser=verifyApp(dir,checks,'그룹 세부 조회 누락');
verifySession(browser,'group-fields.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'group-fields-edges.js',edges,json('native-edges.json'));
verifySession(browser,'group-declaration.js',container,json('native-container.json'),json('native-container-before.json'));
verifySession(browser,'element-media.js',elementMedia,json('native-element-media.json'));
verifySession(browser,'element-media-edges.js',elementEdges,json('native-element-media-edges.json'));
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
console.log('컨테이너와 범위 조회 앱 16행, 문서 51행, 기존 시트와 규칙 224행 확인');
