// 비교 대상 앱에서 사용하는 기준과 별도로, 소유 관계와 규칙 교체의 관찰값을 고정한다.
import {rows} from './list-rows.mjs';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp,verifySession} from './verify-record.mjs';
const dir=process.argv[2];
const json=file=>JSON.parse(readFileSync(join(dir,file)));

const checks=[
  ["목록 제공",true],
  ["목록",true,true,"[object StyleSheetList]",true,true,true],
  ["번호",null,null,true,true,true,true],
  ["서술자",false,true,true,true],
  ["타입",true,true,true,true,true],
  ["소유",true,null,null,"text/css",null,null,false],
  ["규칙 목록",true,true,true,true,true,null,true],
  ["선택자",true,true,1,true,null,"#box"],
  ["인수","TypeError","TypeError","TypeError","TypeError","TypeError"],
  ["분리",true,null,true,null,true],
  ["철자",true,false],
  ["변경","96px",true,true,true,true,true],
  ["복원","128px",true,true,true,true,true],
];
const browser=verifyApp(dir,checks,'styleSheets 누락');
verifySession(browser,'lifecycle.js',rows,json('native.json'),json('native-before.json'));
console.log('스타일시트 목록 앱 13행 및 변경 전 화면 9개, 문서 수명 26행과 플랫폼별 실행 기록 확인');
