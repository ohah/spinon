// 브라우저에서 대조한 앱의 너비와 중첩 구조, 예외를 각각 고정한다.
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
import {rows as lifecycle} from './list-rows.mjs';
import {rows as edits,reentry} from './edit-rows.mjs';
import {rows as declaration,edges as declarationEdges} from './declaration-rows.mjs';

import {rows,edges} from './nested-rows.mjs';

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

const browser=verifyApp(dir,checks,'중첩 규칙 누락');
verifySession(browser,'nested.js',rows,json('native.json'),json('native-before.json'));
verifySession(browser,'nested-edges.js',edges,json('native-edges.json'));
verifySession(browser,'declaration.js',declaration,json('native-declaration.json'));
verifySession(browser,'declaration-edges.js',declarationEdges,json('native-declaration-edges.json'));
verifySession(browser,'edit.js',edits,json('native-edit.json'));
verifySession(browser,'lifecycle.js',lifecycle,json('native-list.json'));
verifySession(browser,'reentry.js',reentry,json('native-reentry.json'));
console.log('중첩 규칙 앱 17행, 문서 28행과 경계 9행, 기존 다섯 입력 90행 확인');
