import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const directory = process.argv[2];
assert.equal(process.argv.length, 3);
const load = name => JSON.parse(readFileSync(join(directory, name + '.json')));
const oracle = load('before');
assert.match(oracle.device.version, /HeadlessChrome\/159\./);
assert.equal(oracle.device.scale, 1);
const order = load('order');
assert.deepEqual(order.result, [['a','b'], ['b','a'], ['b','a']]);
assert.equal(order.device.version, oracle.device.version);

const initial = ['box','empty'];
const cases = [
  ['유지',initial,false,true],
  ['첫째 해제',['empty'],false,false],
  ['둘째 해제',['box'],false,true],
  ['모두 해제',[],false,false],
  ['다시 등록',['empty'],true,true],
  ['종류 변경',['empty'],true,true],
  ['같은 종류',initial,false,true],
  ['해제 후 등록',[],true,true],
];
const rows = [];
const callback = (ids, width) => ids.length
  ? [[true,true,...ids.map(id => [id,id === 'empty' ? 44 : width])]] : [];
for (const stage of ['첫 묶음','다음 묶음','너비 변경','복원']) {
  for (const [name,first,newTarget,active] of cases) {
    let calls;
    if (stage === '첫 묶음') calls = ['앞',...callback(first,72)];
    else if (stage === '다음 묶음') calls = callback(newTarget ? ['box'] : [],72);
    else calls = callback(active ? ['box'] : [],stage === '복원' ? 72 : 88);
    rows.push([stage+' '+name,calls]);
  }
}
assert.deepEqual(oracle.checks,rows);
for (const bundler of ['vite','rspack']) {
  for (const scale of [1,2.625,3]) {
    const capture = load(join(bundler,scale === 1 ? 'chrome' : 'chrome-' + scale));
    assert.equal(capture.scale,scale);
    assert.equal(capture.browser,oracle.device.version);
    assert.deepEqual(capture.checks,rows);
  }
}
// 수정 전과 후의 앱 ID는 매번 다르다. 배율과 소스, CSS, 번들까지 같아야 한다.
const before=load('before-android/android-build');
const after=load('vite/android-build');
assert.match(before.device.app,/^dev\.spinon\.preview\./);
assert.notEqual(before.device.app,after.device.app);
assert.deepEqual({...before,device:{...before.device,app:after.device.app}},after);
const rejected = '실패 Error 1 ' + JSON.stringify(['첫 묶음 첫째 해제',rows[0][1]]);
for (const [step,message] of [['initial','대기'],['run1',rejected]]) {
  const path = 'before-android/android-' + step;
  assert.equal(load(path).filter(r=>r.label===message).length,1);
  const png = readFileSync(join(directory,path+'.png'));
  assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[1080,2400]);
}
console.log('크기 관찰 여덟 조합과 네 단계, 세 배율 일치');
