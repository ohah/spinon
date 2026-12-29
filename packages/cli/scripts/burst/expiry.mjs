import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';

const dir=process.argv[2];
const root=fileURLToPath(new URL('../../../../',import.meta.url));
const read=file=>readFileSync(join(dir,file));
const text=file=>read(file).toString().trim();
const data=JSON.parse(text('runs.json'));
assert.equal(data.version,'0.1.0-draft');
const sources=['App.jsx','App.css','Inspector.java','android.sh','spinon.json'].map(f=>'packages/cli/scripts/burst/'+f);
sources.push('packages/cli/native/SpinonActivity.java','packages/cli/native/SpinonPendingTaps.java',
  'spikes/js-compat/counter-app/build.sh');
const expected=Object.fromEntries(sources.map(p=>[p,digest(readFileSync(join(root,p)))]));
// UI 계수를 넣기 전의 고정 자료에만 당시 사용한 호스트 지문을 적용한다.
if(resolve(dir)===join(root,'spec/internal/evidence/e05-android-expiry-2026-12-29')){
  // iOS 취소 시험 도입 전 기록이다. 다른 폴더는 현재 빌드 스크립트와 비교한다.
  expected['spikes/js-compat/counter-app/build.sh']='718645890f44255d76814f530196e5209cf18e1aa582a9506e06b9a6786c7244';
  expected['packages/cli/native/SpinonActivity.java']='ea535bf2aa1b78832787050879bc0e91a521f56f802f86f7265cc1903a0b1268';
  expected['packages/cli/native/SpinonPendingTaps.java']='c530125e13199078bf2c9e5204898877a4301e20704487a90787bc0c694c0a09';
}
assert.deepEqual(data.sources,expected);
const bundlers=['vite','rspack'];
const stages=['before','first','again'];
assert.deepEqual(data.runs.map(s=>[s.bundler,s.stage]),bundlers.flatMap(b=>stages.map(stage=>[b,stage])));

for(const b of bundlers){
  const rows=data.runs.filter(row=>row.bundler===b);
  assert.equal(new Set(rows.map(s=>s.js)).size,1);
  assert.notEqual(rows[0].apk,rows[1].apk);
  assert.equal(rows[1].apk,rows[2].apk);
  for(const {stage,js,apk,png,text:hash} of rows){
    const prefix=join(b,stage);
    for(const key of [js,apk])assert.match(key,/^[0-9a-f]{64}$/);
    assert.equal(digest(read(prefix+'.png')),png);
    assert.equal(read(prefix+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(read(prefix+'.txt')),hash);
    const trace=text(prefix+'.txt');
    if(b==='vite'&&stage==='first'){
      assert.match(trace,/^INSTRUMENTATION_RESULT: failure= \[시작\] java\.lang\.AssertionError: 시작\nINSTRUMENTATION_CODE: 1$/);
      continue;
    }
    const before=stage==='before';
    const result=before?'failure= ':'observation=';
    const suffix=before?'L] java.lang.AssertionError: ABCDAALRBLE\nINSTRUMENTATION_CODE: 1':'LE]\nINSTRUMENTATION_CODE: 0';
    const timings=[...trace.matchAll(/@(\d+)/g)].map(m=>Number(m[1]));
    assert.equal(timings.length,8);
    assert(timings.every(n=>n<240));
    const match=trace.match(/ wait=(\d+) total=(\d+) /);
    assert(match);
    const [,wait,total]=match.map(Number);
    assert(wait>500&&total>=wait+timings[6]+timings[7]&&total<800);
    const sequence=trace.replaceAll(/@\d+/g,'').replace(match[0],' ');
    assert.equal(sequence,'INSTRUMENTATION_RESULT: '+result+
      '[시작] ABCDE [ABCD] AB [ABCDA] AB [ABCDAA] LB [ABCDAAL] RB [ABCDAALR] B [ABCDAALRB] LBCD E [ABCDAALRB'+suffix);
    console.log(b,stage,wait,total,before?'L':'LE');
  }
}

const prior=join(root,'spec/internal/evidence/e07-moving-content-2026-12-29/gesture');
for(const b of bundlers){
  const old=name=>readFileSync(join(prior,b,'android-'+name));
  const current=name=>read(join(b,'touch',name));
  const baseline=JSON.parse(old('build.json'));
  const build=JSON.parse(current('build.json'));
  assert.equal(build.platform,'android');
  assert.equal(build.bundler,b);
  assert.equal(build.device.version,'17');
  assert.equal(build.device.scale,2.625);
  assert.deepEqual(build.files,baseline.files);
  assert.match(build.binary,/^[0-9a-f]{64}$/);
  assert.notEqual(build.binary,baseline.binary);
  const steps=JSON.parse(current('steps.json'));
  assert.deepEqual(steps,JSON.parse(old('steps.json')));
  assert.deepEqual(steps.map(row=>row.action),['start','pan','replace','fresh','removed']);
  for(const {action} of steps){
    assert.equal(current(action+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
  assert.deepEqual(current('observation.txt'),readFileSync(join(prior,b,'android.txt')));
  console.log(b,'터치 5단계, 직접 취소와 다중 접촉 대조');
}
