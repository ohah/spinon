// 앱과 문서의 독립된 브라우저 비교 결과를 입력별로 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

import {rows as nested,edges as nestedEdges} from './nested-rows.mjs';

import {rows,adoption,media} from './constructed-rows.mjs';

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
