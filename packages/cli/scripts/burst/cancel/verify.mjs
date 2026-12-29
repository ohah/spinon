// 실제 기기 입력을 다시 보내지 않고, 고정 기록과 빌드별 시험 코드 포함 여부를 비교한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {verifyReplacement} from '../replace/verify.mjs';
import {digest} from '../../../src/graph-files.mjs';

const args=process.argv.slice(2);
const android=args[0]==='--android';
if(android)args.shift();
const markers=android?['Ldev/spinon/counter/SpinonActivity;','Ldev/spinon/counter/CancelTestSurface;','spinon-cancel.json']:
  ['SpinonView','CancelTestView','CancelTestApp','CompletedTap','spinon-cancel.json'];
const baseline=markers.slice(0,1);
const modes=['fixture','preview','normal'];

function scan(folder) {
  return modes.map(mode=>{
    const path=join(folder,mode,android?'Spinon.apk':'Spinon.app/Spinon');
    const file=readFileSync(path);
    // APK는 압축된 원본 대신 실제로 로드될 classes.dex의 타입과 문자열을 비교한다.
    const code=android?execFileSync('unzip',['-p',path,'classes.dex'],{maxBuffer:8*1024*1024}):file;
    if(android)assert.equal(code.subarray(0,4).toString(),'dex\n');
    return {mode,size:file.length,sha256:digest(file),found:markers.filter(name=>code.includes(name))};
  });
}

function checkBuilds(records) {
  assert.deepEqual(records.map(row=>row.mode),modes);
  assert.equal(new Set(records.map(row=>row.sha256)).size,modes.length);
  for(const {mode,size,sha256,found} of records){
    assert(Number.isSafeInteger(size)&&size>0);
    assert.match(sha256,/^[a-f0-9]{64}$/);
    assert.deepEqual(found,mode==='fixture'?markers:baseline);
  }
}

const [arg,folder]=args;
if(arg==='--scan'){
  assert.equal(args.length,2);
  const report=scan(folder);
  checkBuilds(report);
  console.log(JSON.stringify(report,null,2));
}else{
  assert.equal(args.length,1);
  const report=JSON.parse(readFileSync(join(arg,'isolation.json'),'utf8'));
  checkBuilds(report);
  for(const [i] of modes.entries()){
    const copy=structuredClone(report);
    copy[i].found=i?markers:baseline;
    assert.throws(()=>checkBuilds(copy),assert.AssertionError);
  }
  for(const b of ['vite','rspack']){
    const result=verifyReplacement(join(arg,b),b,'cancel',android?'android':'ios');
    console.log(b,result.steps+'단계, 반례 '+result.controls+'개 거부');
  }
}
