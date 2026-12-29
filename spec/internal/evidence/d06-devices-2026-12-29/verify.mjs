import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {leakStatus} from '../../../../tools/ci/devices.mjs';

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8');
const record = file => JSON.parse(read(file));
function stopped(name, index, count){
  const result = record('interrupted/'+name+'.json');
  assert.equal(result.platform,name.split('-')[0]);
  assert.equal(result.kind,'full');
  assert.equal(result.restored,true);
  assert.equal(result.exit,0);
  assert.equal(result.steps.length,index+1);
  const {stage,screens,scene} = result.steps.at(-1);
  assert.equal(stage,'cycle');
  assert.equal(scene,undefined);
  assert.deepEqual(screens.map(s=>s.phase),['wide','pressed','active','portrait']);
  for (const [i,screen] of screens.entries()) {
    const n=i?count:4*(index-1);
    assert(screen.labels.includes('입력 '+[n,n,n].join(' ')));
  }
  return screens;
}

for (const [name,index,count] of [['ios-55',14,55],['ios-95',24,95],['android-51',13,51]]) {
  const screens=stopped(name,index,count);
  assert.equal(4*index-count,1);
  assert(screens[3].labels.includes('활성 '+index));
}
const rotate=stopped('android-rotate',1,4);
const portrait=rotate.at(-1);
assert.deepEqual([portrait.width,portrait.height,portrait.button],[1080,2400,147]);
assert(portrait.labels.includes('여백 24 0 24 48.762'));
const resume=stopped('android-active',1,4);
assert(resume[2].labels.includes('활성 0'));
assert(resume[3].labels.includes('활성 1'));
assert.equal(resume[3].button,126);
const paused=stopped('android-stopped',18,72);
assert(paused[2].labels.includes('정지 18'));
assert(paused[3].labels.includes('활성 18'));

const probe=record('leaks/run.json');
assert.equal(probe.kind,'probe');
assert.equal(probe.platform,'ios');
assert.deepEqual(probe.steps.map(s=>s.stage),['initial','cycle','build-error','fixed','reloaded','tap']);
assert.deepEqual(probe.scans.map(s=>s.stage),['initial','end']);
assert.equal(leakStatus(probe.scans),'unavailable');
assert.equal(leakStatus(probe.scans.map(s=>s.host)),'unavailable');
const pid=probe.steps[0].scene.pid;
for (const {host,stage,...scan} of probe.scans) {
  for (const [tool,summary] of [['leaks',scan],['host',host]]) {
    assert.deepEqual(summary,{status:255,leaks:null,bytes:null});
    const output=read('leaks/'+tool+'-'+stage+'.txt');
    assert(output.includes('Failed to get DYLD info for task from parent for pid '+pid+' '));
  }
}
console.log('수집 중단 6건, iOS 누수 도구의 두 실행 경로와 판정 불가 표본 4건 확인');

for (const [name,previous] of [['ios-home',8],['ios-poll',0],['ios-diagnosis',0]]) {
  const data = record('interrupted/'+name+'.json');
  assert.equal(data.steps.length,previous+1);
  assert.equal(data.restored,true);
  const markers = read('interrupted/'+name+'.txt').trim().split('\n');
  const screens = markers.filter(s=>s.startsWith('SPINON_CYCLE ')).map(s=>JSON.parse(s.slice(13)));
  assert.deepEqual(screens.map(v=>v.phase),['wide','pressed','active','portrait']);
  for(const [i,screen] of screens.entries()){
    const n=4*(previous+Number(i>0));
    assert(screen.labels.includes('입력 '+[n,n,n].join(' ')));
  }
  assert(screens[2].labels.includes('활성 '+(previous+1)));
  if(name==='ios-home')assert.equal(screens[2].transition,undefined);
  else assert.deepEqual(screens[2].transition,['foreground','timeout']);
  if(name==='ios-diagnosis')assert(markers.includes('SPINON_HOME 2 4'));
}
console.log('홈 전환 검사에서 실패한 세 시도와 복귀 후 누적 입력 대조');

const fourth=record('interrupted/ios-fourth.json');
assert.equal(fourth.steps.length,4);
const late=read('interrupted/ios-fourth.txt').trim().split('\n').map(s=>JSON.parse(s.slice(13)));
assert.deepEqual(late.map(v=>v.phase),['wide','pressed','active','portrait']);
assert.deepEqual(late[2].transition,['foreground','timeout']);
assert(late[2].labels.includes('활성 4')&&late[2].labels.includes('입력 16 16 16'));
assert.deepEqual(record('interrupted/ios-loop.json').steps[1].screens[2].transition,['foreground','background']);
const combined=record('interrupted/ios-combined.json');
assert.deepEqual(combined.steps[1].screens[2].transition,['foreground','home','background']);
const traces=record('interrupted/ios-trace.json');
const samples=read('interrupted/ios-trace.txt').trim().split('\n');
assert.equal(samples.length,16);
for(let i=1;i<=8;i++){
  const cycle=traces.steps[i];
  assert.equal(cycle.stage,'cycle');
  const count=i*4;
  assert(cycle.screens[2].labels.includes('입력 '+[count,count,count].join(' ')));
  const rows=samples.filter(s=>s.startsWith(i+' SPINON_HOME ')).map(s=>s.split(' ').slice(2).map(Number));
  assert.deepEqual(rows.map(row=>row.slice(1)),[[4,4,4,4],[3,4,3,3]]);
  assert(rows[0][0]>=0&&rows[0][0]<rows[1][0]&&rows[1][0]<=5000);
}
console.log('실행 루프 단축 성공과 4회차 실패, 상태 조회 8회와 두 상태를 요구한 단축 실행 확인');
