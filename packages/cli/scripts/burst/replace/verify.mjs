// 현재 앱에서 얻은 노드 번호로 선택 시점과 이후 제출을 구분한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {recordedHost} from '../recorded-host.mjs';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';

const positive=n=>Number.isSafeInteger(n)&&n>0;
const hashes=(prefix,names)=>Object.fromEntries(names.map(name=>
  [name,digest(readFileSync(new URL(prefix+name,import.meta.url)))]));
const sources=hashes('./',['spinon.json','App.css','App.jsx']);

function inspect(folder,run,bundler,profile,platform){
  const pan=profile==='pan',cancel=profile==='cancel',replaced=profile==='replace';
  assert(pan||replaced||cancel);
  assert(['android','ios'].includes(platform));
  const {steps}=run;
  assert.deepEqual(steps.map(s=>s.action),replaced?
    ['start','replace','fresh','removed']:['start',profile,'first','fresh','removed']);
  assert.equal(run.version,'0.1.0-draft');
  assert.equal(run.bundler,bundler);
  assert.equal(run.profile,profile);
  assert.equal(run.platform,platform);
  assert.equal(run.exit,0);
  assert.deepEqual(run.sources,sources);
  const specific=platform==='ios'?['ios.mm','ios_taps.h']:['SpinonActivity.java','SpinonPendingTaps.java'];
  const expectedSources=hashes('../../../native/',[...specific,'app.h','tap_frames.h']);
  const [main]=specific;
  expectedSources[main]=recordedHost(folder,platform,expectedSources[main]);
  if(cancel)Object.assign(expectedSources,hashes('../cancel/',[platform==='ios'?'Touch.mm':'CancelTestSurface.java']));
  assert.deepEqual(run.hostSources,expectedSources);
  const first=steps[0],changed=steps.at(-3);
  const start=first.frames.buttons[0],end=changed.frames.buttons[0];
  assert(positive(start)&&positive(end)&&start!==end);
  assert.match(first.scene.pid,/^[1-9]\d*$/);
  const {x,y,width,height}=first.frame;
  assert([x,y,width,height].every(n=>Number.isFinite(n)&&n>0));
  const pid=first.scene.pid;
  const sampled=cancel&&platform==='android';
  if(sampled){
    // 개발 루프의 직전 관찰과 현재 관찰 사이에 타이머가 버튼을 바꾸면 두 번째 제출만 빠질 수 있다.
    assert(Array.isArray(run.published));
    const frames=run.published.length===4?[1,3,4,5]:[1,2,3,4,5];
    assert.deepEqual(run.published,frames.map((n,i)=>[1,i+1,n,first.scene.sceneKey.sequence+n-1]));
  }
  let previous=[];
  const events=['start'];
  for(const step of steps){
    const {action,labels,button,ui,scene,frames}=step;
    const initial=action==='start'||action==='pan'||action==='cancel';
    if(cancel){
      if(platform==='android'){
        if(action==='cancel')events.push('down','cancel','late','late');
        if(!initial)events.push('down','up');
      }else{
        if(action==='cancel')events.push('began','hold','cancelled','late','late','lift');
        if(!initial)events.push('began','tap');
      }
      if(action==='first')events.push('duplicate');
      assert.deepEqual(step.gesture,{pid,events});
    }
    const tapped=action==='fresh'||action==='removed';
    assert.deepEqual(labels,[initial?'0 0':tapped?'1 1':'1 0']);
    assert.equal(button,initial?'처음':'교체');
    assert.deepEqual(step.frame,first.frame);
    if(action!=='start')assert(positive(step.elapsedMs));
    assert.equal(scene.source,'gpu-submit');
    assert.equal(scene.pid,pid);
    assert.equal(scene.scheduler.policy,'strict-priority-fifo');
    assert.deepEqual(frames.buttons,[initial?start:end]);
    const [processId,closed,submissions,refused]=frames.trace;
    assert.equal(processId,Number(pid));
    assert.equal(closed,false);
    assert.equal(frames.trace.length,!replaced||initial?3:4);
    assert.deepEqual(refused,!replaced||initial?undefined:[[3,2,3]]);
    assert.equal(submissions.length,scene.frame);
    assert(positive(scene.frame)&&scene.frame<=16);
    assert.deepEqual(submissions.slice(0,previous.length),previous);
    previous=submissions;
    const selections=[];
    for(const [index,row] of submissions.entries()){
      assert.deepEqual(row.slice(0,2),[1,index+1]);
      if(row.length===2)continue;
      assert.equal(row.length,9);
      selections.push(row);
    }
    const pressed=initial?0:action==='removed'?3:tapped?2:1;
    const direct=pressed+Number(!initial&&replaced);
    const unavailable=cancel&&platform==='ios'&&action!=='start'?(initial?2:3):0;
    assert.deepEqual(ui,{pid,attempts:direct+unavailable,direct,queued:0,full:0,unavailable,
      cleared:0,expired:0,stale:0,taken:0,depth:0,peak:0});
    assert.deepEqual(scene.scheduler.commands.presented,{accepted:pressed,removed:pressed,failed:0,full:0});
    const frame=initial?1:action==='removed'?5:tapped?4:3;
    assert.equal(scene.frame,frame);
    if(sampled){
      assert(positive(scene.revision));
      assert.deepEqual(run.published[scene.revision-1],[1,scene.revision,frame,scene.sceneKey.sequence]);
    }else assert.equal(scene.revision,frame);
    const key=first.scene.sceneKey;
    const delta=Math.min(frame-1,3);
    assert.deepEqual(scene.sceneKey,{...key,sequence:key.sequence+frame-1,
      document:key.document+delta,render:key.render+delta});
    assert.equal(selections.length,pressed);
    if(!initial){
      const before=replaced?first.scene:steps[1].scene;
      const expected=[before,changed.scene,steps.at(-2).scene];
      for(const [i,row] of selections.entries()){
        const {frame,sceneKey}=expected[i];
        assert([sceneKey.sequence,sceneKey.generation,sceneKey.document,sceneKey.render].every(positive));
        assert.equal(row[1],frame+1);
        const control=pan?selections[0][2]:1;
        if(pan)assert(positive(control)&&control>1);
        const current=control+(i===0?0:i+1+Number(replaced));
        assert.deepEqual(row.slice(2,4),[current,current]);
        assert.deepEqual(row.slice(4),[sceneKey.sequence,sceneKey.generation,sceneKey.document,sceneKey.render,
          // 핸들러를 제거해도 버튼은 선택된다. 호출 수와 문서 버전은 그대로다.
          i===0?start:end]);
      }
    }
  }
}

export function verifyReplacement(folder,bundler,profile,platform){
  const run=JSON.parse(readFileSync(join(folder,'run.json')));
  inspect(folder,run,bundler,profile,platform);
  for(const step of run.steps){
    const png=readFileSync(join(folder,step.action+'.png'));
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(png),step.png);
  }
  const changes=[
    s=>{s[0].frames.buttons[0]=s.at(-3).frames.buttons[0];},
    s=>{s.at(-2).frames.trace[0]++;},
    s=>{s.at(-3).frames.trace[1]=true;},
    s=>{s.at(-1).labels=['1 2'];},
    s=>{s.at(-2).scene.sceneKey.document++;},
    s=>{s.at(-1).frames.trace[2].pop();},
    s=>{s.at(-2).frames.trace[2].at(-1)[8]++;},
    s=>{s.at(-1).ui.attempts++;},
  ];
  if(profile==='replace')changes.push(
    s=>{s[1].frames.trace.pop();},
    s=>{s[1].frames.trace[3].push([3,2,3]);},
    ...[0,1,2].map(index=>s=>{s[1].frames.trace[3][0][index]++;}),
  );
  if(profile==='cancel')changes.push(
    s=>{s[1].gesture.events.splice(1,1);},
    s=>{s[1].gesture.events.splice(3,1);},
    s=>{s[1].gesture.events.reverse();},
    s=>{s[2].gesture.events.pop();},
    s=>{s[3].gesture.pid='0';},
    s=>{s[1].ui.unavailable--;},
    s=>{s[2].ui.direct++;},
    s=>{s[1].frames.trace[2].push([1,2]);},
    s=>{s[1].scene.sceneKey.sequence++;},
    s=>{s[1].labels=['1 0'];},
    s=>{s[2].frames.trace[2][1][2]++;},
  );
  if(profile==='cancel'&&platform==='android')changes.push(
    s=>{s[2].scene.revision++;},
    s=>{s[1].scene.revision++;},
    s=>{s[3].frames.trace[2].splice(1,1);},
  );
  for(const mutate of changes){
    const copy=structuredClone(run);
    mutate(copy.steps);
    assert.throws(()=>inspect(folder,copy,bundler,profile,platform),assert.AssertionError);
  }
  let controls=changes.length;
  if(profile==='cancel'&&platform==='android'){
    for(const mutate of [
      a=>a.splice(-2,1),a=>a.reverse(),a=>a.push(a.at(-1)),a=>a[0][0]++,
      a=>a.at(-1)[1]++,a=>a.at(-2)[2]++,a=>a[0][3]++,
    ]){
      const copy=structuredClone(run);
      mutate(copy.published);
      assert.throws(()=>inspect(folder,copy,bundler,profile,platform),assert.AssertionError);
      controls++;
    }
  }
  return {platform,bundler,profile,steps:run.steps.length,controls};
}
if(process.argv[1]===fileURLToPath(import.meta.url)){
  for(const platform of ['android','ios'])for(const bundler of ['vite','rspack'])for(const profile of ['replace','pan']){
    console.log(verifyReplacement(join(process.argv[2],platform,profile+'-'+bundler),bundler,profile,platform));
  }
}
