import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyApp} from '../../../../tools/css-reference/cssom-sheets/verify-record.mjs';

const dir=process.argv[2];
// 그리기 여부와 별개로 상자의 좌표와 원본의 가로·세로를 확인한다.
const checks=[
  ['초기',72,48,24,16,24,24,72,48,'visible','첫 그림',true],
  ['숨김',36,24,24,16,24,24,36,24,'hidden','첫 그림',true],
  ['너비 없음',0,18,24,16,24,24,0,18,'visible','첫 그림',true],
  ['높이 없음',27,0,24,16,24,24,27,0,'visible','첫 그림',true],
  ['빈 상자',0,0,24,16,24,24,0,0,'visible','첫 그림',true],
  ['빈 내용',0,26,24,16,24,24,22,48,'visible','첫 그림',true],
  ['숨긴 테두리',30,14,24,16,24,24,52,36,'hidden','첫 그림',true],
  ['숨긴 채로 교체',30,14,10,10,24,24,52,36,'hidden','둘째 그림',true],
  ['다시 표시',30,14,10,10,24,24,52,36,'visible','둘째 그림',true],
  ['두 번째 빈 상자',0,0,10,10,24,24,0,0,'visible','둘째 그림',true],
  ['빈 상태에서 복원',0,0,24,16,24,24,0,0,'visible','첫 그림',true],
  ['복원',72,48,24,16,24,24,72,48,'visible','첫 그림',true],
];
verifyApp(dir,checks,'숨김 상자와 원본 누락');
const read=path=>readFileSync(join(dir,path));
const json=path=>JSON.parse(read(path));
const first=json('first/android-build.json');
const before=json('before/vite/android-build.json');
for(const key of ['css','bundler'])assert.equal(first[key],before[key]);
for(const key of ['scale','version','viewport'])assert.deepEqual(first.device[key],before.device[key]);
for(const key of ['input','source']){
  assert.match(first[key],/^[0-9a-f]{64}$/);
  assert.notEqual(first[key],before[key]);
}
const labels=json('first/android-run1.json').map(row=>row.label).filter(s=>s.startsWith('실패'));
assert.deepEqual(labels,['실패 NotSupportedError 변환했거나 단일 상자가 아닌 요소입니다']);
assert.equal(read('first/android-run1.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
console.log('숨긴 그림과 빈 상자, 좌표와 원본 변경 12행, 첫 상자 조회 오류 확인');
