import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const root=process.argv[2];
const read=file=>readFileSync(join(root,file),'utf8');

for(const variant of ['strict','weighted','delay']){
  const run=JSON.parse(read(variant+'/run.json'));
  assert.equal(run.platform,'android');
  assert.equal(run.kind,'probe');
  assert.equal(run.exit,0);
  assert.equal(run.restored,true);
  assert.equal(run.scheduler,variant==='weighted'?'weighted-8-4-1-fifo':undefined);
  assert.deepEqual(run.events.filter(e=>e.type.endsWith('-error')).map(e=>[e.type,e.generation]),
    [['build-error',1],['runtime-error',3]]);
  assert.deepEqual(run.steps.map(s=>s.stage),['initial','cycle','build-error','fixed','reloaded','tap']);
  assert.deepEqual(run.steps.map(s=>s.scene.generation),[1,1,1,2,4,4]);
  const cycle=run.steps[1].screens;
  assert.deepEqual(cycle.map(s=>s.phase),['wide','pressed','active','portrait']);
  for(const [i,screen] of run.steps.flatMap(s=>s.screens).entries()){
    const n=[0,0,4,4,4,4,0,0,1][i];
    assert.ok(screen.labels.includes('입력 '+[n,n,n].join(' ')));
  }
}

const trace=read('delay/trace.txt').split(/\r?\n/);
const down=trace.filter(s=>s.includes(': down '));
assert.equal(down.length,5);
assert.ok(down[3].endsWith(' 2'));
assert.equal(trace.filter(s=>s.includes(': dispatch ')).length,5);
assert.equal(trace.filter(s=>s.endsWith(': api 0')||s.endsWith(': retry 0')).length,5);
for(const b of ['vite','rspack']){
  const observation=read(b+'/observation.txt');
  const result=observation.match(/^INSTRUMENTATION_RESULT: observation=(.+)$/m)?.[1];
  assert.ok(result);
  assert.match(observation,/^INSTRUMENTATION_CODE: 0$/m);
  const intervals=[...result.matchAll(/@(\d+)/g)].map(m=>+m[1]);
  assert.equal(intervals.length,6);
  assert.ok(intervals.every(v=>v>=0&&v<240));
  assert.equal(result.replaceAll(/@\d+/g,''),
    '[시작] ABCDE [ABCD] AB [ABCDA] AB [ABCDAA] LB [ABCDAAL] RB [ABCDAALR] B [ABCDAALRB]');
  console.log(b,intervals.join(','));
}

// 이 실행에서 발생한 과부하를 보존한다. 처리량 목표치로 사용하지 않는다.
const stress=read('stress/trace.txt').split(/\r?\n/);
const presses=stress.filter(s=>s.includes(': press '));
const dispatches=stress.filter(s=>s.includes(': dispatch '));
const overflow=presses.filter(s=>s.endsWith(' 3'));
assert.deepEqual([presses.length,dispatches.length,overflow.length],[64,50,14]);
assert.ok(JSON.parse(read('stress/run.json')).steps[1].screens[1].labels.includes('입력 50 50 50'));
