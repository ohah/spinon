// 압축 형식만 바꾼 한도 거부, 재시도와 이후 복구를 네 가지 서명 앱에서 비교한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {checkUpdate} from '../../../tools/ci/update-result.mjs';

import {readPolicy} from '../src/ota-preview.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,mode,...extra]=process.argv.slice(2);
assert.ok(dir&&(!mode||mode==='--binaries')&&!extra.length);

// 로컬 수집 직후에만 실행한다. 공개키가 든 설정은 저장소에 복사하지 않는다.
function checkBinary(path,platform){
  const policy=readPolicy(join(path,'policy.json'),platform,'dev.spinon.notes','runtime:0.1.0',
    {'max-wire-bytes':'131072'});
  const bytes=platform==='ios'?readFileSync(join(path,'A','Spinon.app','Spinon')):
    execFileSync('unzip',['-p',join(path,'A','Spinon.apk'),'lib/arm64-v8a/libcounter.so'],
      {maxBuffer:128*1024*1024});
  const literal=Buffer.from(policy+'\0');
  assert.notEqual(bytes.indexOf(literal),-1);
  assert.equal(bytes.indexOf(literal),bytes.lastIndexOf(literal));
  return {binary:digest(bytes),policy:digest(literal)};
}
for(const bundler of ['vite','rspack'])for(const platform of ['android','ios']){
  const path=join(dir,bundler,platform);
  const data=JSON.parse(readFileSync(join(path,'result.json')));
  const check=value=>checkUpdate(path,bundler,platform,value,undefined,131072);
  const summary=check(data);
  assert.equal(summary.observations,23);
  const controls=[
    d=>{d.size.limit++;},
    d=>{d.size.header--;},
    d=>{d.size.removed=false;},
    d=>{d.size.rawDigest=d.size.encodedDigest;},
    d=>{d.size.normal.reusedObjects++;},
    d=>{d.size.raw.snapshotId=d.graphs.A.snapshotId;},
    d=>{d.size.normal.wireBytes++;},
    d=>{d.size.raw.wireBytes--;},
    d=>{d.size.raw.gzipObjects=1;},
    d=>{d.size.normal.gzipObjects=0;},
    d=>{d.observations.splice(2,2);},
    d=>{d.observations[2].state.attempt=1;},
    d=>{d.observations[2].state.highWater=1;},
    d=>{d.observations[2].state.trial=true;},
    d=>{d.observations[2].state.reports.push({});},
    d=>{d.observations[3].expected='B+';},
    d=>{d.observations[4].state.starting=false;},
    d=>{d.observations[5].state.trial=true;},
    d=>{d.observations[6].state.highWater=0;},
    d=>{d.observations[6].png='0'.repeat(64);},
  ];
  for(const change of controls){
    const altered=structuredClone(data);
    change(altered);
    assert.throws(()=>check(altered),assert.AssertionError);
  }
  if(mode){
    assert.equal(digest(readFileSync(join(path,'B.spu'))),data.size.encodedDigest);
    console.log(JSON.stringify({bundler,platform,...checkBinary(path,platform)}));
    continue;
  }
  console.log(bundler,platform,data.size.raw.wireBytes,'거절',data.size.normal.wireBytes,
    '허용',summary.observations,'단계',controls.length,'반례 거절');
}
