// 앱이 자체 비교에 쓴 값도 변경 전 Chrome에서 얻은 고정값과 대조한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp} from '../../../../tools/css-reference/cssom-sheets/verify-record.mjs';

const dir=process.argv[2];
const checks=[
  ["이미지 크기 제공",true],
  ["생성","IMG","img","[object HTMLImageElement]",true,true,"TypeError"],
  ["기본",0,0,0,0,""],
  ["이름공간",true,false],
  ["width",true,true,"function","function","TypeError"],
  ["height",true,true,"function","function","TypeError"],
  ["naturalWidth",true,true,"function","undefined","TypeError"],
  ["naturalHeight",true,true,"function","undefined","TypeError"],
  ["alt",true,true,"function","function","TypeError"],
  ["공백",31," \t+31.5px"],
  ["백분율",80,"80%"],
  ["음수",0,"-8"],
  ["뒤 문자",2,"2e3"],
  ["범위 끝",4294967295,"4294967295"],
  ["범위 초과",0,"4294967296"],
  ["큰 수",0,"999999999999999999999999"],
  ["기호",0,"+ 4"],
  ["소수",0,".7"],
  ["정수화",12,"12"],
  ["부호",0,"0"],
  ["정수 끝",2147483647,"2147483647"],
  ["상한",0,"0"],
  ["감기",3,"3"],
  ["무한대",0,"0"],
  ["결측",0,"0"],
  ["변환",27,24,"null","24","null"],
  ["오류","TypeError","TypeError",27,24],
  ["읽기 전용",false,false,0,0],
  ["복제",true,27,0,"복제","null",24],
  ["종류","IMG","img","[object HTMLImageElement]","첫 그림"],
  ["앱 읽기 전용",false,false],
  ["초기",72,48,24,16,84,60,"첫 그림","72","30",true],
  ["스타일 지정",48,25,24,16,60,37,"첫 그림","72","30",true],
  ["너비 편집",54,25,24,16,66,37,"첫 그림","72","30",true],
  ["스타일 해제",72,48,24,16,84,60,"첫 그림","72","30",true],
  ["원본 교체",40,24,10,10,52,36,"둘째 그림","72","30",true],
  ["원본 복원",72,48,24,16,84,60,"첫 그림","72","30",true],
  ["앱 생성",42,27,0,0,"새 그림","42"],
  ["앱 복제",true,42,27,"새 그림",0],
];
// 배율 2.625의 내용 상자에서 양쪽 2px 테두리는 각각 물리 픽셀 5개다.
const scaled=structuredClone(checks);
for(const [key,width,height] of [
  ['초기',83.80952453613281,59.80952453613281],
  ['스타일 지정',59.80952453613281,36.80952453613281],
  ['너비 편집',65.80952453613281,36.80952453613281],
  ['스타일 해제',83.80952453613281,59.80952453613281],
  ['원본 복원',83.80952453613281,59.80952453613281],
]) scaled.find(row=>row[0]===key).splice(5,2,width,height);
verifyApp(dir,checks,'이미지 크기 누락',{'chrome-2.625.json':scaled});
const load=path=>readFileSync(join(dir,path));
const json=path=>JSON.parse(load(path));
const first=json('startup/android-build.json');
const second=json('before/vite/android-build.json');
for(const key of ['source','input','css','bundler']) assert.equal(first[key],second[key]);
for(const key of ['scale','version','viewport']) assert.deepEqual(first.device[key],second.device[key]);
const script=build=>build.files.find(file=>file.name==='app.js').sha256;
assert.match(script(first),/^[a-f0-9]{64}$/);
assert.notEqual(script(first),script(second));
const failure=load('startup/trace.txt').toString();
assert.match(failure,/op=eval status=-4 /);
assert.match(failure,/error=TypeError: 지원하지 않는 속성 img\.width host_document_changed=false/);
const rows=json('startup/android-initial.json');
assert.ok(rows.length>0&&rows.every(r=>r.label===''&&!r.role?.endsWith('Button')));
assert.equal(load('startup/android-initial.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
console.log('이미지 속성 전달 전과 조회 전의 두 실패 및 원본과 표시 크기 39행 확인');
