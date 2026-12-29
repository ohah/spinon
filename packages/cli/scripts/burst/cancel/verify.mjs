// Simulator의 이벤트와 비교용 실행 파일 검사는 분리한다. 재검사할 때 앱을 실행하지 않는다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyReplacement} from '../replace/verify.mjs';
import {digest} from '../../../src/graph-files.mjs';

const markers=['SpinonView','CancelTestView','CancelTestApp','CompletedTap','spinon-cancel.json'];
const modes=['fixture','preview','normal'];
function scan(folder) {
  return modes.map(mode=>{
    const file=readFileSync(join(folder,mode,'Spinon.app','Spinon'));
    return {mode,size:file.length,sha256:digest(file),found:markers.filter(name=>file.includes(name))};
  });
}

function checkBuilds(records) {
  assert.deepEqual(records.map(row=>row.mode),modes);
  assert.equal(new Set(records.map(row=>row.sha256)).size,modes.length);
  for(const {mode,size,sha256,found} of records){
    assert(Number.isSafeInteger(size)&&size>0);
    assert.match(sha256,/^[a-f0-9]{64}$/);
    assert.deepEqual(found,mode==='fixture'?markers:['SpinonView']);
  }
}

const [arg,folder]=process.argv.slice(2);
if(arg==='--scan'){
  assert.equal(process.argv.length,4);
  const report=scan(folder);
  checkBuilds(report);
  console.log(JSON.stringify(report,null,2));
}else{
  assert.equal(process.argv.length,3);
  const report=JSON.parse(readFileSync(join(arg,'isolation.json'),'utf8'));
  checkBuilds(report);
  for(const [i] of modes.entries()){
    const copy=structuredClone(report);
    copy[i].found=i?markers:['SpinonView'];
    assert.throws(()=>checkBuilds(copy),assert.AssertionError);
  }
  for(const b of ['vite','rspack']){
    const result=verifyReplacement(join(arg,b),b,'cancel','ios');
    console.log(b,result.steps+'단계, 반례 '+result.controls+'개 거부');
  }
}
