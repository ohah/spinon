// 보관한 세 실행만 대조한다. 스레드 이름에 따른 분류로 일반 조사 기준을 변경하지 않는다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../../../../spec/internal/evidence/',import.meta.url));
const checker=fileURLToPath(new URL('check.mjs',import.meta.url));
const runs=[
  ['e07-moving-content-2026-12-29/android',31,35,[2,2,2,13,14,14,22]],
  ['d06-devices-2026-12-29/soak/records/android',30,32,[17,18]],
  ['e07-android-threads-2026-12-29/android',30,33,[8,10,18,26,29]],
];
const middle=values=>values.toSorted((a,b)=>a-b)[2];

function compare(steps,summary){
  assert.equal(summary.platform,'android');
  assert.equal(summary.taps,120);
  assert.equal(summary.recovered,1);
  const pid=steps[0].scene.pid;
  assert.match(pid,/^[1-9]\d*$/);
  const ids=new Map(),added=[],counts=[],binders=[];
  const pattern=new RegExp('^\\[binder:'+pid+'_[A-Fa-f0-9]+\\]$');
  for(const [index,step] of steps.slice(0,32).entries()){
    assert.equal(step.stage,index===0?'initial':index===31?'end':'cycle');
    assert.equal(step.scene.pid,pid);
    const observed=new Set();
    let binderCount=0;
    for(const {tid,name} of step.threadList){
      assert.match(tid,/^[1-9]\d*$/);
      assert(!observed.has(tid));
      observed.add(tid);
      const binder=pattern.test(name);
      if(binder)binderCount++;
      if(ids.has(tid))assert.equal(ids.get(tid),binder);
      else {
        if(index){
          assert(binder);
          added.push(index);
        }
        ids.set(tid,binder);
      }
    }
    assert(observed.has(pid)&&!ids.get(pid));
    assert.equal(observed.size,ids.size);
    assert.equal(observed.size,step.memory.threads);
    counts.push(observed.size);
    binders.push(binderCount);
  }
  assert.equal(counts.length,32);
  const nonBinder=counts[0]-binders[0];
  assert(counts.every((n,i)=>n-binders[i]===nonBinder));
  const early=middle(counts.slice(6,11)),late=middle(counts.slice(26,31));
  assert.equal(summary.stats.threads.early,early);
  assert.equal(summary.stats.threads.late,late);
  assert.equal(summary.stats.threads.change,late-early);
  assert.equal(summary.investigate,late-early>=4);
  assert.deepEqual(added,summary.threadObservations.changes.flatMap(c=>c.added.map(()=>c.step)));
  return {early,late,added,initial:counts[0],end:counts.at(-1),nonBinder};
}

for(const [path,first,last,additions] of runs){
  const dir=join(root,path);
  const summary=JSON.parse(execFileSync(process.execPath,[checker,dir],{encoding:'utf8'}));
  const {steps}=JSON.parse(readFileSync(join(dir,'run.json')));
  const observed=compare(steps,summary);
  assert.equal(observed.early,first);
  assert.equal(observed.late,last);
  assert.deepEqual(observed.added,additions);
  for(const alter of [
    data=>{data[7].memory.threads++;},
    data=>{data[2].threadList[0].tid=data[2].threadList[1].tid;},
    data=>{data[28].scene.pid='0';},
    data=>{data[2].threadList.find(t=>t.name.startsWith('[binder:')).name='다른 이름';},
    data=>{data[3].threadList.find(t=>t.name.startsWith('[binder:')).name='[binder:0_1]';},
    data=>{data[4].threadList.pop();data[4].memory.threads--;},
  ]){
    const copy=structuredClone(steps);
    alter(copy);
    assert.throws(()=>compare(copy,summary),assert.AssertionError);
  }
  console.log(path,JSON.stringify(observed));
}
