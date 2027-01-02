// 현재 앱에서 얻은 노드 번호로 선택 시점과 이후 제출을 구분한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {application,reasonProfiles,renderSources} from './inputs.mjs';
import {recordedApp,recordedControls,recordedFrameSources,recordedHost,recordedTapHistory,recordedTapProbe} from '../recorded-host.mjs';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';

const positive=n=>Number.isSafeInteger(n)&&n>0;
const hashes=(prefix,names)=>Object.fromEntries(names.map(name=>
  [name,digest(readFileSync(new URL(prefix+name,import.meta.url)))]));
const codes={replace:-7,resize:-8,rename:-9};
function inputHashes(profile){
  return Object.fromEntries(['spinon.json','App.css','App.jsx'].map(name=>[
    name,digest(readFileSync(new URL(application(profile,name),import.meta.url))),
  ]));
}

function inspect(folder,run,bundler,profile,platform){
  const pan=profile==='pan',cancel=profile==='cancel',replaced=reasonProfiles.includes(profile);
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
  assert.deepEqual(run.sources,inputHashes(profile));
  const specific=platform==='ios'?['ios.mm','ios_taps.h']:['SpinonActivity.java','SpinonPendingTaps.java'];
  const prior=recordedFrameSources(folder,platform);
  const expectedSources={...hashes('../../../native/',specific),...(prior??renderSources())};
  const [main]=specific;
  if(!prior)expectedSources['app.h']=recordedApp(folder,platform,expectedSources['app.h']);
  if(!prior)expectedSources['controls.rs']=recordedControls(folder,platform,expectedSources['controls.rs']);
  if(!prior)expectedSources['tap_history.rs']=recordedTapHistory(folder,platform,expectedSources['tap_history.rs']);
  if(!prior)expectedSources['tap_probe.rs']=recordedTapProbe(folder,platform,expectedSources['tap_probe.rs']);
  expectedSources[main]=recordedHost(folder,platform,expectedSources[main]);
  if(cancel)Object.assign(expectedSources,hashes('../cancel/',[platform==='ios'?'Touch.mm':'CancelTestSurface.java']));
  // 보관한 iOS 취소 기록은 보류 입력을 주입하는 별도 뷰를 추가하기 전의 시험 진입점이다.
  if(prior&&cancel&&platform==='ios'){
    expectedSources['Touch.mm']='8c5fe90c92e4ebfb215b371fd0b20e56f50a111783fa9e565227e272a9a76786';
  }
  assert.deepEqual(run.hostSources,expectedSources);
  const first=steps[0],changed=steps.at(-3);
  const start=first.frames.buttons[0],end=changed.frames.buttons[0];
  const same=profile==='rename'||profile==='resize';
  assert(positive(start)&&positive(end));
  assert.equal(start===end,same);
  assert.match(first.scene.pid,/^[1-9]\d*$/);
  const {x,y,width,height}=first.frame;
  assert([x,y,width,height].every(n=>Number.isFinite(n)&&n>0));
  const pid=first.scene.pid;
  const detailed=replaced&&!prior;
  const sampled=(cancel&&platform==='android')||detailed;
  // 이전 기록에는 누름 표시 복원 제출이 없다. 현재 iOS 이동 시험의 첫 탭은
  // 교체와 표시 복원이 끝난 상태가 한 번의 제출에 나타나는 경우도 있다.
  const restores=(pan||cancel)&&!prior;
  const firstEnd=platform==='ios'&&pan&&changed.scene.frame===2?2:4;
  const ends=restores?[1,firstEnd,firstEnd+2,firstEnd+4]:[1,3,4,5];
  const chosen=[2,ends[1]+1,ends[2]+1];
  // 제출, 검사 파일 작성, 세션 관찰은 서로 다른 순번이다. 제어 순번까지 함께 대조한다.
  const skipped=Number(detailed&&platform==='android'&&changed.scene.frame===2);
  if(sampled&&restores){
    // 도구는 중간 제출을 놓칠 수 있지만 각 입력이 끝난 장면은 관찰해야 한다.
    let last=0;
    for(const [index,row] of run.published.entries()){
      const frame=row[2];
      assert(positive(frame)&&frame>last&&frame<=8);
      assert.deepEqual(row,[1,index+1,frame,frame+1]);
      last=frame;
    }
    assert.equal(last,8);
  }else if(sampled){
    // 개발 루프의 직전 관찰과 현재 관찰 사이에 타이머가 버튼을 바꾸면 두 번째 제출만 빠질 수 있다.
    assert(Array.isArray(run.published));
    const frames=run.published.length===4?[1,3,4,5]:[1,2,3,4,5];
    if(skipped)assert.equal(frames.length,4);
    assert.deepEqual(run.published,frames.map((n,i)=>[
      1,i+1,n-(i?skipped:0),first.scene.sceneKey.sequence+n-1,
    ]));
  }
  let previous=[],observed=0;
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
    assert.equal(button,initial||profile==='resize'?'처음':'교체');
    if(profile==='resize'&&!initial){
      const f=step.frame;
      assert.deepEqual(f,changed.frame);
      assert.equal(f.height,height);
      assert.equal(f.y,y);
      assert(positive(f.width)&&Math.abs(f.width-width*200/240)<=1);
      assert(Number.isFinite(f.x)&&Math.abs((2*f.x+f.width)-(2*x+width))<=2);
      assert(f.x<x+width/2 && f.x+f.width>x+width/2);
    }else assert.deepEqual(step.frame,first.frame);
    if(action!=='start')assert(positive(step.elapsedMs));
    assert.equal(scene.source,'gpu-submit');
    assert.equal(scene.pid,pid);
    assert.equal(scene.scheduler.policy,'strict-priority-fifo');
    assert.deepEqual(frames.buttons,[initial?start:end]);
    const [processId,closed,submissions,refused]=frames.trace;
    assert.equal(processId,Number(pid));
    assert.equal(closed,false);
    assert.equal(frames.trace.length,!replaced||initial?3:4);
    const row=prior?[3,2,3]:[3,2-skipped,3-skipped,codes[profile]];
    assert.deepEqual(refused,!replaced||initial?undefined:[row]);
    const pressed=initial?0:action==='removed'?3:tapped?2:1;
    const frame=ends[pressed];
    assert.equal(submissions.length,frame);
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
    const direct=pressed+Number(!initial&&replaced);
    const unavailable=cancel&&platform==='ios'&&action!=='start'?(initial?2:3):0;
    assert.deepEqual(ui,{pid,attempts:direct+unavailable,direct,queued:0,full:0,unavailable,
      cleared:0,expired:0,stale:0,taken:0,depth:0,peak:0});
    assert.deepEqual(scene.scheduler.commands.presented,{accepted:pressed,removed:pressed,failed:0,full:0});
    assert.equal(scene.frame,frame-(initial?0:skipped));
    if(sampled){
      assert(positive(scene.revision));
      assert.deepEqual(run.published[scene.revision-1],[1,scene.revision,scene.frame,scene.sceneKey.sequence]);
    }else if(restores){
      // 이동 및 iOS 취소는 전체 관찰 기록을 남기지 않는다. 같은 화면과 다음 화면에서 가능한 관찰 횟수만 대조한다.
      assert(positive(scene.revision));
      const advance=scene.revision-observed;
      assert(initial&&action!=='start'?advance===0:advance>0&&advance<=frame-(pressed?ends[pressed-1]:0));
      observed=scene.revision;
    }else assert.equal(scene.revision,frame);
    const key=first.scene.sceneKey;
    const delta=[0,2,3,3][pressed];
    assert.deepEqual(scene.sceneKey,{...key,sequence:key.sequence+frame-1,
      style:key.style+(restores?2*pressed:Number(profile==='resize'&&!initial)),
      document:key.document+delta,render:key.render+delta});
    assert.equal(selections.length,pressed);
    if(!initial){
      const before=replaced?first.scene:steps[1].scene;
      const expected=[before,changed.scene,steps.at(-2).scene];
      for(const [i,row] of selections.entries()){
        const {sceneKey}=expected[i];
        assert([sceneKey.sequence,sceneKey.generation,sceneKey.document,sceneKey.render].every(positive));
        assert.equal(row[1],chosen[i]);
        const control=pan?selections[0][2]:1;
        if(pan)assert(positive(control)&&control>1);
        // controls()가 조회 도중 문서를 한 번 더 제출할 수 있다. 제어 순번은 complete()마다 하나다.
        let current=control;
        if(restores&&i){
          const advance=row[2]-selections[i-1][2];
          const submissions=ends[i]-ends[i-1];
          assert(positive(row[2])&&(advance===submissions||advance===submissions-1));
          current=row[2];
        }else if(i)current+=ends[i]-1+Number(replaced)-skipped;
        assert.deepEqual(row.slice(2,4),[current,current]);
        assert.deepEqual(row.slice(4),[sceneKey.sequence,sceneKey.generation,sceneKey.document,sceneKey.render,
          // 핸들러를 제거해도 버튼은 선택된다. 호출 수와 문서 버전은 그대로다.
          i===0?start:end]);
      }
    }
  }
}

// 보존한 시험의 변조 검사는 사본의 실행 자료와 원본 위치의 소스 지문을 사용한다.
export function verifyReplacement(input,bundler,profile,platform,folder=input){
  const run=JSON.parse(readFileSync(join(input,'run.json')));
  inspect(folder,run,bundler,profile,platform);
  for(const step of run.steps){
    const png=readFileSync(join(input,step.action+'.png'));
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(png),step.png);
  }
  const changes=[
    s=>{s[0].frames.buttons[0]=s.at(-3).frames.buttons[0]+Number(['rename','resize'].includes(profile));},
    s=>{s.at(-2).frames.trace[0]++;},
    s=>{s.at(-3).frames.trace[1]=true;},
    s=>{s.at(-1).labels=['1 2'];},
    s=>{s.at(-2).scene.sceneKey.document++;},
    s=>{s.at(-1).frames.trace[2].pop();},
    s=>{s.at(-2).frames.trace[2].at(-1)[8]++;},
    s=>{s.at(-1).ui.attempts++;},
  ];
  if(reasonProfiles.includes(profile))changes.push(
    s=>{s[1].frames.trace.pop();},
    s=>{s[1].frames.trace[3].push([3,2,3]);},
    ...[0,1,2].map(index=>s=>{s[1].frames.trace[3][0][index]++;}),
  );
  if(['cancel','pan'].includes(profile)&&!recordedFrameSources(folder,platform))changes.push(
    s=>{s.at(-1).frames.trace[2].at(-2)[3]++;},
    s=>{s.at(-1).frames.trace[2].at(-2).splice(2,2,1,1);},
    s=>{s[2].scene.sceneKey.style--;},
    s=>{s.at(-1).frames.trace[2].pop();},
  );
  if(reasonProfiles.includes(profile)&&!recordedFrameSources(folder,platform))changes.push(
    s=>{s[1].scene.revision++;},
    s=>{s[1].scene.frame++;},
    s=>{s[1].frames.trace[2].splice(1,1);},
    s=>{s[2].frames.trace[2].at(-1)[3]++;},
    s=>{s[1].frames.trace[3][0].pop();},
    s=>{s[1].frames.trace[3][0][3]=-3;},
    s=>{s.at(-1).frames.trace[3][0][3]=1;},
    s=>{s[1].frames.trace[3][0].push(-7);},
    s=>{s[1].frames.buttons[0]=s[0].frames.buttons[0]+(profile==='replace'?0:1);},
  );
  if(profile==='resize')changes.push(
    s=>{s[1].scene.sceneKey.style=s[0].scene.sceneKey.style;},
    s=>{s[1].frame.width=s[0].frame.width;},
    s=>{for(const row of s.slice(1))row.frame.x+=15;},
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
  const detailed=reasonProfiles.includes(profile)&&!recordedFrameSources(folder,platform);
  if((profile==='cancel'&&platform==='android')||detailed){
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
  if(detailed){
    for(const name of Object.keys(renderSources())){
      const copy=structuredClone(run);
      delete copy.hostSources[name];
      assert.throws(()=>inspect(folder,copy,bundler,profile,platform),assert.AssertionError);
      controls++;
    }
    return {platform,bundler,profile,steps:run.steps.length,observed:run.published.length,reason:run.steps[1].frames.trace[3][0][3],controls};
  }
  return {platform,bundler,profile,steps:run.steps.length,controls};
}
// 전체 관찰 로그를 저장하기 전의 실패 자료다. 가정한 행은 메모리에서만 검사한다.
function checkGap(root){
  const folder=join(root,'diagnostic/tree');
  const raw=JSON.parse(readFileSync(join(folder,'run.json')));
  const check=run=>inspect(folder,run,'vite','resize','android');
  assert(!Object.hasOwn(raw,'published'));
  assert.throws(()=>check(raw),assert.AssertionError);
  const sample={...raw,published:[[1,1,1,2],[1,2,2,4],[1,3,3,5],[1,4,4,6]]};
  check(sample);
  for(const change of [
    r=>{r.published[1][3]--;},
    r=>{r.published[1][2]++;},
    r=>{r.published.splice(1,0,[1,2,2,3]);},
    r=>{r.steps[1].frames.trace[2].splice(1,1);},
    r=>{r.steps[1].frames.trace[3][0]=[3,2,3,-8];},
    r=>{r.steps[2].frames.trace[2][3][2]++;},
    r=>{r.steps[3].scene.frame++;},
  ]){
    const copy=structuredClone(sample);
    change(copy);
    assert.throws(()=>check(copy),assert.AssertionError);
  }
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  if(process.argv[3]==='--gap-test')checkGap(process.argv[2]);
  else replay();
}

function replay(){
  const profiles=process.argv[3]==='--reasons'?reasonProfiles:['replace','pan'];
  for(const platform of ['android','ios'])for(const bundler of ['vite','rspack'])for(const profile of profiles){
    const result=verifyReplacement(join(process.argv[2],platform,profile+'-'+bundler),bundler,profile,platform);
    console.log(process.argv[3]==='--reasons'?JSON.stringify(result):result);
  }
}
