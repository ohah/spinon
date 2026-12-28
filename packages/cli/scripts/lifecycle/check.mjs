import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const integer=n=>assert.ok(Number.isSafeInteger(n)&&n>0);
const median=values=>values.toSorted((a,b)=>a-b)[Math.floor(values.length/2)];
const label=(screen,key)=>{
  const values=screen.labels.filter(s=>s.startsWith(key+' '));
  assert.equal(values.length,1);
  return values[0].slice(key.length+1);
};

// /proc 상태와 ps는 서로 다른 시점이므로 개수 차이와 ID 교체를 따로 집계한다.
function threadChanges(steps) {
  const changes=[],differences=[],renamed=[];
  let previous;
  for(const [i,{threadList,scene,memory}] of steps.entries()){
    assert.ok(Array.isArray(threadList));
    const current=new Map();
    for(const {tid,name} of threadList){
      assert.match(tid,/^[1-9]\d*$/);
      assert.equal(current.has(tid),false);
      assert.ok(typeof name==='string'&&name.trim());
      current.set(tid,name);
    }
    assert.ok(current.has(scene.pid));
    if(current.size!==memory.threads)differences.push([i,memory.threads,current.size]);
    if(i>0&&i<=31){
      const changed=(a,b)=>[...a].filter(([id])=>!b.has(id));
      for(const [tid,name] of current){
        if(previous.has(tid)&&previous.get(tid)!==name)
          renamed.push({step:i,tid,from:previous.get(tid),to:name});
      }
      const added=changed(current,previous),removed=changed(previous,current);
      if(added.length||removed.length)changes.push({step:i,added,removed});
    }
    previous=current;
  }
  return {changes,differences,renamed};
}

function verify(run){
  const {platform,steps,scans,events}=run;
  const ios=platform==='ios';
  assert.ok(ios||platform==='android');
  assert.equal(run.kind,'full');
  assert.equal(run.exit,0);
  assert.equal(run.restored,true);
  assert.deepEqual(steps.map(v=>v.stage),['initial',...Array(30).fill('cycle'),'end','build-error','fixed','reloaded','tap']);
  const duration=steps[31].ms-steps[0].ms;
  assert.ok(duration>=600000);
  assert.deepEqual(events.filter(e=>e.type.endsWith('-error')),[
    {type:'build-error',generation:1,code:'BUILD',file:'App.jsx',row:36},
    {type:'runtime-error',generation:3,code:'RUNTIME',file:'App.jsx',row:2},
  ]);
  assert.deepEqual(events.filter(e=>['submitted','reloaded'].includes(e.type)).map(e=>[e.type,e.generation]),
    [['submitted',1],['reloaded',2],['submitted',2],['reloaded',3],['reloaded',4],['submitted',4]]);
  const ref=steps[0].scene;
  const ids=new Set(),sessions=new Set();
  const unit=ios?1:2.625;
  const pauses=Number(label(steps[0].screens[0],'활성'));
  assert.ok(Number.isInteger(pauses)&&pauses>=0);
  for(const [i,item] of steps.entries()){
    const {stage,screens,scene,memory,ms}=item;
    assert.ok(ms>(i?steps[i-1].ms:0));
    const cycle=stage==='cycle';
    const generation=i<=32?1:i===33?2:4;
    assert.equal(scene.generation,generation);
    assert.equal(scene.scale,ios?3:unit);
    for(const size of scene.viewport)assert.ok(Number.isFinite(size)&&size>0);
    assert.deepEqual(scene.viewport,ref.viewport);
    assert.deepEqual(scene.bounds,ref.bounds);
    assert.equal(scene.bounds[3],48*scene.scale);
    integer(scene.frame);
    integer(scene.node);
    integer(scene.revision);
    assert.match(scene.pid,/^[1-9]\d*$/);
    assert.deepEqual(Object.keys(memory).sort(),ios?['rssKiB','threads']:['nativeKiB','pssKiB','rssKiB','threads']);
    Object.values(memory).forEach(integer);
    const last=i?steps[i-1]:null;
    if(last?.scene.generation===generation){
      assert.equal(scene.node,last.scene.node);
      assert.equal(scene.pid,last.scene.pid);
      if(cycle||stage==='tap'){
        assert.ok(scene.frame>last.scene.frame);
        assert.ok(scene.revision>last.scene.revision);
      }
    }
    const phases=cycle?['wide','pressed','active','portrait']:[stage==='tap'?'recovered':'portrait'];
    assert.deepEqual(screens.map(s=>s.phase),phases);
    const marker=label(screens[0],'세션');
    assert.match(marker,/^[a-f0-9]{8}$/);
    if(last?.scene.generation===generation){
      assert.equal(marker,label(last.screens[0],'세션'));
    } else {
      assert.ok(!ids.has(scene.pid)&&!sessions.has(marker));
      ids.add(scene.pid);
      sessions.add(marker);
    }
    for(const {phase,...screen} of screens){
      const wide=phase!=='portrait'&&phase!=='recovered';
      assert.equal(screen.width>screen.height,wide);
      assert.ok(screen.labels.includes('회전 시험'));
      assert.equal(label(screen,'세션'),marker);
      const before=phase==='wide'||phase==='pressed';
      const expectedPauses=generation===1?pauses+Math.min(30,i)-Number(before):0;
      const count=generation===1?4*(Math.min(30,i)-Number(phase==='wide')):Number(stage==='tap');
      assert.equal(label(screen,'활성'),String(expectedPauses));
      assert.equal(label(screen,'입력'),[count,count,count].join(' '));
      assert.ok(Math.abs(screen.button-(wide?56:48)*unit)<1);
      assert.ok(screen.x>0&&screen.y>0&&screen.x<screen.width&&screen.y<screen.height);
      const edges=label(screen,'여백').split(' ').map(Number);
      assert.ok(edges.length===4&&edges.every(n=>Number.isFinite(n)&&n>=0));
      if(!wide){
        const [x,y,w,h]=scene.bounds;
        const factor=ios?scene.scale:1;
        assert.ok(Math.abs(screen.x*factor-x-w/2-edges[3]*scene.scale)<1);
        assert.ok(Math.abs(screen.y*factor-y-h/2-edges[0]*scene.scale)<1);
      }
    }
  }
  assert.deepEqual(scans.map(s=>s.stage),ios?['initial','end']:[]);
  const cycles=steps.slice(1,31);
  const stats={};
  for(const key of Object.keys(steps[0].memory)){
    const values=cycles.map(s=>s.memory[key]);
    const early=median(values.slice(5,10)),late=median(values.slice(-5));
    stats[key]={early,late,change:late-early,min:Math.min(...values),max:Math.max(...values)};
  }
  const {rssKiB,threads}=stats;
  const investigate=rssKiB.change>16384||rssKiB.change>.2*rssKiB.early||threads.change>=4;
  const result={platform,duration,cycles:cycles.length,taps:120,recovered:1,stats,investigate,scans};
  if(steps.some(s=>s.threadList!==undefined)){
    assert.equal(platform,'android');
    result.threadObservations=threadChanges(steps);
  }
  return result;
}

assert.ok(process.argv.length>=3,'결과 폴더가 필요합니다');
for(const dir of process.argv.slice(2)){
  const read=name=>readFileSync(join(dir,name));
  const data=JSON.parse(read('run.json'));
  for(const stage of ['initial','end','recovered'])
    assert.equal(read(stage+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  const result=verify(data);
  // 결함을 심은 복사본은 정상 집계가 나오면 안 된다.
  for(const change of [
    r=>{r.steps[3].screens[1].labels=r.steps[3].screens[0].labels;},
    r=>{r.steps[22].scene.pid='1';},
    r=>{r.steps[7].scene.frame=r.steps[6].scene.frame;},
    r=>{r.steps[24].memory.rssKiB=0;},
    r=>{r.steps[10].screens[2].labels=r.steps[10].screens[1].labels;},
    r=>{r.steps[31].ms=599000;},
    r=>{r.events.push({type:'submitted',generation:3});},
    r=>{r.steps.pop();},
    ...(result.threadObservations?[
      r=>{delete r.steps[3].threadList;},
      r=>{r.steps[1].threadList.push(r.steps[1].threadList[0]);},
      r=>{const s=r.steps[5];s.threadList=s.threadList.filter(t=>t.tid!==s.scene.pid);},
    ]:[]),
  ]){
    const altered=structuredClone(data);
    change(altered);
    assert.throws(()=>verify(altered),assert.AssertionError);
  }
  console.log(JSON.stringify(result));
}
