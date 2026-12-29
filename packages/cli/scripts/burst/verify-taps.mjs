// 같은 앱의 입력 묶음마다 UI, 제출 직후의 JS 계수와 화면 결과를 구분한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';
import {verifyPressure} from './verify-pressure.mjs';

const fingerprint=platform=>Object.fromEntries((platform==='ios'
  ? ['ios.mm','ios_taps.h'] : ['SpinonActivity.java','SpinonPendingTaps.java']).map(name=>
  [name,digest(readFileSync(new URL('../../native/'+name,import.meta.url)))]));
const expected=[
  // 전체, 직행, 보류, 포화, 기한 초과, 꺼냄, 최대 깊이
  [0,0,0,0,0,0,0],
  [5,1,3,1,0,3,3],
  [11,2,7,2,3,4,3],
  [12,3,7,2,3,4,3],
];

function check({steps,hostSources:collected},hostSources) {
  assert.deepEqual(collected,hostSources);
  assert.equal(steps.length,expected.length);
  for (const [index,{scene,ui}] of steps.entries()) {
    const [attempts,direct,queued,full,expired,taken,peak]=expected[index];
    assert.deepEqual(ui,{
      pid:scene.pid,attempts,direct,queued,full,expired,taken,peak,
      unavailable:0,cleared:0,stale:0,depth:0,
    });
    assert.equal(ui.attempts,ui.direct+ui.queued+ui.full+ui.unavailable);
    assert.equal(ui.queued,ui.expired+ui.cleared+ui.stale+ui.taken+ui.depth);
    assert.equal(ui.direct+ui.taken,scene.scheduler.commands.presented.accepted);
  }
}

export function verifyTaps(folder,bundler,profile,platform='android') {
  verifyPressure(folder,bundler,profile,platform);
  const hostSources=fingerprint(platform);
  // 접근성 갱신 순서를 바꾸기 전의 세 경로에만 당시의 Android 호스트를 대조한다.
  const evidence=fileURLToPath(new URL('../../../../spec/internal/evidence/',import.meta.url));
  const key=profile+'-'+bundler;
  if(platform==='android' && [
    join(evidence,'e05-android-tap-counters-2026-12-29',key),
    join(evidence,'s08-tap-frames-2026-12-29','android',key),
    join(evidence,'s08-tap-frames-2026-12-29','off','android'),
  ].includes(resolve(folder)))hostSources['SpinonActivity.java']='500d68f3de6faba2e1ca3bc16baf809bd1630dd975e40a1a6a9330e635db6af0';
  const data=JSON.parse(readFileSync(join(folder,'run.json')));
  check(data,hostSources);
  for (const field of Object.keys(data.steps[2].ui)) {
    const copy=structuredClone(data);
    copy.steps[2].ui[field]++;
    assert.throws(()=>check(copy,hostSources),assert.AssertionError);
  }
  for (const name of Object.keys(hostSources)) {
    const copy=structuredClone(data);
    delete copy.hostSources[name];
    assert.throws(()=>check(copy,hostSources),assert.AssertionError);
  }
  console.log(profile,bundler,'탭 12건, 직행 3건, 보류 후 전달 4건, 용량 거절 2건, 만료 3건');
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  assert(process.argv.length===3 || (process.argv.length===4 && process.argv[3]==='ios'));
  for(const profile of ['strict','weighted'])for(const bundler of ['vite','rspack']){
    verifyTaps(join(process.argv[2],profile+'-'+bundler),bundler,profile,process.argv[3]);
  }
}
