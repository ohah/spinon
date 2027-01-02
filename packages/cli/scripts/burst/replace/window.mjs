// 제어 순번과 제출 순번, 개발 루프의 관찰 순번을 각각 비교한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';
import {recordedApp,recordedControls,recordedHost,recordedTapHistory,recordedTapProbe} from '../recorded-host.mjs';
import {decodeScheduler} from '../../../src/inspect-scheduler.mjs';
import {renderSources,sizeSources,windowInput,windowProfiles} from './inputs.mjs';

const positive=n=>Number.isSafeInteger(n)&&n>0;
const cases={
  retained:{nodes:256,reason:0},
  evicted:{nodes:257,reason:-3},
  moved:{nodes:14,reason:-6},
};

function expectedSources(profile,platform){
  const hash=name=>digest(readFileSync(new URL('../../../native/'+name,import.meta.url)));
  const native=platform==='ios'?['ios.mm','ios_taps.h']:['SpinonActivity.java','SpinonPendingTaps.java'];
  return {
    hostSources:{...Object.fromEntries(native.map(file=>[file,hash(file)])),...renderSources(),...sizeSources()},
    sources:Object.fromEntries(['App.css','App.jsx','spinon.json'].map(file=>[file,digest(windowInput(profile,file))])),
  };
}

function inspect(run,{platform,bundler,profile,hostSources,sources}){
  const {nodes,reason}=cases[profile];
  const {steps,published}=run;
  const moved=profile==='moved';
  assert.deepEqual([run.version,run.platform,run.bundler,run.profile,run.exit],
    ['0.1.0-draft',platform,bundler,profile,0]);
  assert.deepEqual(run.hostSources,hostSources);
  assert.deepEqual(run.sources,sources);
  // 거절된 손가락은 호출 수를 늘리지 않는다. 정상 탭 두 번 뒤 처리기를 없앤다.
  const expected=reason?
    [['start',1,0],['hold',3,0],['fresh',4,1],['next',5,2],['removed',6,2]]:
    [['start',1,0],['hold',4,1],['fresh',5,2],['removed',6,2]];
  assert.deepEqual(steps.map(s=>s.action),expected.map(s=>s[0]));
  const first=steps[0];
  const pid=first.scene.pid;
  assert.match(pid,/^[1-9]\d*$/);
  const [button]=first.frames.buttons;
  assert(positive(button));
  const {x,y,width,height}=first.frame;
  assert([x,y,width,height].every(positive));
  assert(Math.abs(width/height-2.5)<0.02);
  // 2·3번 제출 사이에는 파일 관찰이 생략될 수 있다. 제출 자체는 아래에서 6건 모두 확인한다.
  const seen=published.map(row=>row[3]-1);
  const required=expected.map(([,n])=>n);
  assert.deepEqual(seen,[1,2,3,4,5,6].filter(n=>required.includes(n)||seen.includes(n)));
  assert.deepEqual(published,seen.map((n,i)=>[1,i+1,n,n+1]));
  const start=moved?2:8;
  const trace=[[1,1],[1,2,1,1,2,1,start,start,button],[1,3]];
  for(let n=4;n<=6;n++){
    // 거절도 제어 정보를 한 번 갱신하지만 화면 제출은 추가하지 않는다.
    const current=n-1+Number(reason!==0);
    const previous=start+n-2;
    const from=n===4&&!reason?2:current;
    const to=n===4&&!reason?3:current;
    trace.push([1,n,from,to,n,1,previous,previous,button]);
  }
  for(const [index,[action,submitted,count]] of expected.entries()){
    const {frame,labels,ui,scene,frames,inspectedNodes}=steps[index];
    const initial=action==='start';
    if(!initial)assert(positive(steps[index].elapsedMs));
    assert.equal(steps[index].button,'처음');
    assert.deepEqual(labels,[initial?'0 0 0':'1 1 '+count]);
    if(moved&&!initial){
      assert.deepEqual(frame,{...first.frame,y:steps[1].frame.y});
      assert(Math.abs(frame.y-y-132*height/96)<=1);
      assert(frame.y>y+height);
    }else assert.deepEqual(frame,first.frame);
    assert.equal(inspectedNodes,nodes-7);
    assert.deepEqual(scene.sceneSize,{documentNodes:nodes,renderBoxes:6,images:0});
    assert.equal(scene.pid,pid);
    assert.equal(scene.source,'gpu-submit');
    const version=start+Math.min(submitted-1,4);
    assert.deepEqual(scene.sceneKey,{generation:1,document:version,render:version,style:0,
      environment:0,intrinsicSize:0,scroll:0,sequence:submitted+1});
    assert.equal(scene.frame,submitted);
    assert.deepEqual(published[scene.revision-1],[1,scene.revision,scene.frame,submitted+1]);
    const calls=initial?0:submitted-2;
    const direct=calls+Number(!initial&&reason!==0);
    assert.deepEqual(ui,{pid,attempts:direct,direct,unavailable:0,queued:0,taken:0,cleared:0,
      expired:0,stale:0,full:0,depth:0,peak:0});
    const {policy,...stats}=scene.scheduler;
    assert.equal(policy,'strict-priority-fifo');
    assert.deepEqual(decodeScheduler([false,stats]),scene.scheduler);
    assert.deepEqual(stats.commands.presented,{accepted:calls,removed:calls,failed:0,full:0});
    const rows=[Number(pid),false,trace.slice(0,submitted)];
    if(!initial&&reason)rows.push([[3,2,3,reason]]);
    assert.deepEqual(frames,{buttons:[button],trace:rows});
  }
}

export function verifyWindow(root,platform,bundler,profile){
  const folder=join(root,platform,profile+'-'+bundler);
  const run=JSON.parse(readFileSync(join(folder,'run.json')));
  const args={platform,bundler,profile,...expectedSources(profile,platform)};
  const main=platform==='ios'?'ios.mm':'SpinonActivity.java';
  args.hostSources[main]=recordedHost(folder,platform,args.hostSources[main]);
  args.hostSources['app.h']=recordedApp(folder,platform,args.hostSources['app.h']);
  args.hostSources['controls.rs']=recordedControls(folder,platform,args.hostSources['controls.rs']);
  args.hostSources['tap_history.rs']=recordedTapHistory(folder,platform,args.hostSources['tap_history.rs']);
  args.hostSources['tap_probe.rs']=recordedTapProbe(folder,platform,args.hostSources['tap_probe.rs']);
  const check=record=>{
    inspect(record,args);
    for(const step of record.steps){
      const png=readFileSync(join(folder,step.action+'.png'));
      assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
      assert.equal(step.png,digest(png));
    }
  };
  check(run);
  const changes=[
    r=>{r.steps[1].scene.frame++;},r=>{r.steps[1].scene.source='file';},
    r=>{r.exit=1;},r=>{r.profile='replace';},r=>{r.sources['App.jsx']='';},
    r=>{r.published.reverse();},r=>{r.published.shift();},r=>{r.published.at(-1)[2]--;},
    r=>{r.published[1][3]++;},r=>{r.steps[1].scene.pid='0';},r=>{r.steps[1].scene.revision++;},
    r=>{r.steps.at(-1).png='';},r=>{r.steps[2].frame.y+=25;},r=>{r.steps[1].labels=['1 1 2'];},
    r=>{r.steps[1].inspectedNodes++;},r=>{r.steps[1].scene.sceneSize.documentNodes++;},
    r=>{r.steps[0].scene.sceneSize.images++;},r=>{r.steps[2].scene.sceneSize.renderBoxes++;},
    r=>{r.steps[1].ui.expired++;},r=>{r.steps[1].ui.direct--;},r=>{r.steps[1].frames.buttons[0]++;},
    r=>{r.steps[2].scene.scheduler.commands.presented.accepted++;},
    r=>{r.steps.at(-1).scene.scheduler.commands.presented.removed--;},
    r=>{r.steps[1].scene.sceneKey.sequence++;},r=>{r.steps[1].frames.trace[2].pop();},
    r=>{r.steps[1].frames.trace[1]=true;},r=>{r.steps.pop();},
    ...Object.keys(args.hostSources).map(name=>r=>{delete r.hostSources[name];}),
    ...Array.from({length:9},(_,i)=>r=>{r.steps[2].frames.trace[2][3][i]++;}),
  ];
  if(cases[profile].reason){
    changes.push(r=>{r.steps[1].frames.trace.pop();},
      ...[0,1,2,3].map(i=>r=>{r.steps[1].frames.trace[3][0][i]++;}));
  }else changes.push(r=>{r.steps[1].frames.trace.push([[3,2,3,-3]]);});
  for(const change of changes){
    const copy=structuredClone(run);
    change(copy);
    assert.throws(()=>check(copy),assert.AssertionError);
  }
  return {platform,bundler,profile,...cases[profile],steps:run.steps.length,observations:run.published.length,
    controls:changes.length};
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  assert.deepEqual(windowProfiles,Object.keys(cases));
  for(const platform of ['android','ios'])for(const bundler of ['vite','rspack'])for(const profile of windowProfiles){
    console.log(JSON.stringify(verifyWindow(process.argv[2],platform,bundler,profile)));
  }
}
