// 버튼 순서와 보류 수는 실행 기록에서 추론하지 않고 시험에서 보낸 접촉으로 계산한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../../src/graph-files.mjs';
import {verifyReplacement} from '../replace/verify.mjs';
import {sources} from './sources.mjs';
import {pendingArchive,recordedControls,recordedHost,recordedTapHistory} from '../recorded-host.mjs';

assert.ok(process.argv.length===3||(process.argv.length===4&&process.argv[3]==='--recorded'));
const root=process.argv[2];
const reference=process.argv[3]?pendingArchive:root;
const json=path=>JSON.parse(readFileSync(join(root,path)));
const live=sources();
live['controls.rs']=recordedControls(reference,'ios',live['controls.rs']);
live['tap_history.rs']=recordedTapHistory(reference,'ios',live['tap_history.rs']);
const host='../../../native/ios.mm';
const previous='1311faedeeec3dc0fffdf88bde727e820e1fa96dde5275347f22062aaedf9328';
assert.notEqual(live[host],previous);
const buttons=Array.from('ABCDELR',(label,i)=>({label,frame:{x:32,y:148+i*68,width:220,height:58}}));
const nodes=[12,14,16,18,20,22,24];
const points={start:'',plain:'AB',duplicates:'ABCD',hold:'ABC',swipe:'ABC',fresh:'D'};
const markers=['SpinonView','CancelTestView','CompletedTap','PendingTestView','pendingSample',
  'spinon-pending.json','SPINON_S08_PENDING'];
function binary(record,fixture){
  assert.match(record.sha256,/^[0-9a-f]{64}$/);
  assert.ok(Number.isSafeInteger(record.size)&&record.size>0);
  assert.deepEqual(record.found,fixture?markers:['SpinonView']);
}
function isolation(){
  const rows=json('isolation.json');
  assert.deepEqual(rows.map(({name,dev,probe,cancel})=>[name,dev,probe,cancel]),[
    ['product',false,'1','1'],['preview',true,'0','1'],['probe',true,'1','0'],['fixture',true,'1','1']
  ]);
  assert.equal(new Set(rows.map(row=>row.executable.sha256)).size,4);
  for(const row of rows)binary(row.executable,row.name==='fixture');
}

function inputs(before){
  let shown=0,down=0,tracking=false,depth=0,peak=0;
  let attempts=0,direct=0,queued=0,cleared=0,unavailable=0,taken=0;
  const events=[];
  const sample=()=>[shown,down,tracking,depth,attempts,queued,cleared,unavailable];
  function receive(event){
    const start=sample();
    if(event==='began'){
      down=shown;
      tracking=true;
    }else if(event==='tap'){
      tracking=false;
      attempts++;
      if(direct+queued===batchStart)direct++;
      else {
        queued++;
        depth++;
        peak=Math.max(peak,depth);
      }
    }else if(event==='duplicate'||event==='late'){
      attempts++;
      unavailable++;
      if(before){
        cleared+=depth;
        depth=0;
      }
    }else if(event==='cancelled'||event==='pan'){
      if(event==='cancelled')tracking=false;
      cleared+=depth;
      depth=0;
    }
    events.push([event,start,sample()]);
  }
  let batchStart=0;
  return (step,pid,revision)=>{
    shown=revision;
    const {action}=step;
    batchStart=direct+queued;
    if(action==='start')receive('start');
    else{
      const count=action==='fresh'?1:action==='duplicates'?4:2;
      for(let i=0;i<count;i++){
        receive('began');
        receive('tap');
        if(i>0&&action==='duplicates')receive('duplicate');
      }
      if(action==='hold'||action==='swipe'){
        receive('began');
        receive(action==='hold'?'hold':'pan');
        receive('cancelled');
        receive('late');
        receive('late');
        receive(action==='hold'?'lift':'release');
      }
    }
    assert.deepEqual(step.gesture,{pid,events});
    taken+=depth;
    depth=0;
    assert.deepEqual(step.ui,{pid,attempts,direct,queued,cleared,taken,depth,peak,unavailable,
      stale:0,full:0,expired:0});
  };
}

function checkScene(step,pid,frames,count,style,run){
  const {scene}=step;
  const frame=frames.length;
  assert.equal(scene.pid,pid);
  assert.equal(scene.source,'gpu-submit');
  assert.equal(scene.frame,frame);
  assert.deepEqual(scene.sceneKey,{generation:1,document:count+2,render:count+2,style,environment:0,
    intrinsicSize:0,scroll:0,sequence:frame+1});
  assert.deepEqual(run.published[scene.revision-1],[1,scene.revision,frame,frame+1]);
  assert.deepEqual(step.trace,[Number(pid),false,frames]);
  const scheduler=scene.scheduler;
  assert.equal(scheduler.policy,'strict-priority-fifo');
  assert.equal(scheduler.version,'0.1.0-draft');
  assert.equal(scheduler.capacity,64);
  assert.equal(scheduler.peak,1);
  assert.equal(scheduler.stopped,false);
  assert.deepEqual(scheduler.depth,[0,0,0]);
  assert.deepEqual(scheduler.selected,{timer:count?count+1:0,network:0,frame:0,settings:0});
  const commands=['button','external','modules','presented','script','snapshot','style','text','viewport'];
  assert.deepEqual(Object.keys(scheduler.commands).sort(),commands);
  for(const name of commands){
    const accepted=name==='presented'?count:Number(name==='script');
    assert.deepEqual(scheduler.commands[name],{accepted,removed:accepted,failed:0,full:0});
  }
}

const pictures=[];
function verify(group,suite){
  const folder=join(group,suite);
  const before=group==='before';
  const run=json(join(folder,'run.json'));
  assert.equal(run.version,'0.1.0-draft');
  assert.equal(run.bundler,before?'vite':group);
  assert.equal(run.suite,suite);
  assert.equal(run.exit,0);
  const recorded=before?previous:recordedHost(join(reference,folder),'ios',live[host]);
  assert.deepEqual(run.sources,{...live,[host]:recorded});
  assert.deepEqual(run.device,{os_version:'iOS 26.2',screen_dimensions:{
    width:1206,height:2622,density:3,width_points:402,height_points:874
  }});
  binary(run.binary,true);
  const actions=suite==='queue'?['start','plain','duplicates','fresh']:['start','hold','swipe','fresh'];
  assert.deepEqual(run.steps.map(s=>s.action),actions);
  const pid=run.steps[0].scene.pid;
  assert.match(pid,/^[1-9][0-9]*$/);
  let last=0;
  for(const [index,row] of run.published.entries()){
    const frame=row[2];
    assert.ok(Number.isSafeInteger(frame)&&frame>last);
    assert.deepEqual(row,[1,index+1,frame,frame+1]);
    last=frame;
  }
  const input=inputs(before);
  const frames=[[1,1]];
  let log='';
  for(const [index,step] of run.steps.entries()){
    const {action}=step;
    assert.deepEqual(step.points,Array.from(points[action],label=>[142,177+68*'ABCD'.indexOf(label)]));
    assert.deepEqual(step.buttons,buttons);
    assert.deepEqual(step.nodes,nodes);
    const start=frames.length;
    input(step,pid,index?start:0);
    // 여러 탭이 한 번에 도착하면 모두 같은 장면에서 시작하고 각 전달 직전에 다시 선택한다.
    const accepted={start:'',plain:'AB',duplicates:before?'A':'ABCD',hold:'A',swipe:'A',fresh:'D'};
    for(const name of accepted[action]){
      const frame=frames.length+1,document=log.length+2;
      frames.push([1,frame,start,frame-1,frame,1,document,document,nodes['ABCD'.indexOf(name)]]);
      log+=name;
    }
    // 이 입력에서 A 단독은 별도 복원 제출 없이 끝난다. 스타일 순번은 제출 횟수와 구분한다.
    if(['B','D'].includes(accepted[action].at(-1)))frames.push([1,frames.length+1]);
    const styles=suite==='cancel'?[0,2,4,6]:before?[0,4,6,8]:[0,4,10,12];
    checkScene(step,pid,frames,log.length,styles[index],run);
    assert.deepEqual(step.labels,['결과 '+(log||'시작')]);
    const bytes=readFileSync(join(root,folder,action+'.png'));
    assert.equal(digest(bytes),step.png);
    pictures.push({bytes,log});
  }
  assert.equal(run.published.length,run.steps.at(-1).scene.revision);
}
isolation();
for(const group of ['before','vite','rspack']){
  for(const suite of ['queue','cancel'])verify(group,suite);
}
for(const [bundler,name,short] of [
  ['vite','original-pan'],['vite','original-cancel'],['rspack','original-cancel'],
  ['rspack','original-pan',true],['rspack','repeat-pan']
]){
  const profile=name.endsWith('pan')?'pan':'cancel';
  const result=verifyReplacement(join(root,bundler,name),bundler,profile,'ios',join(reference,bundler,name));
  assert.equal(result.steps,5);
  assert.equal(result.controls,profile==='pan'?12:23);
  const {steps}=json(join(bundler,name,'run.json'));
  assert.deepEqual(steps.map(s=>s.scene.frame),short?[1,1,2,4,6]:[1,1,4,6,8]);
  assert.deepEqual(steps.map(s=>s.frames.buttons),[[12],[12],[14],[14],[14]]);
}
const byResult=new Map();
for(const {bytes,log} of pictures){
  const {width,height,rgba}=decodeRgbaPng(bytes);
  assert.deepEqual([width,height],[1206,2622]);
  // 시각이 바뀌는 상태 표시줄을 제외하고 결과 문구와 버튼 일곱 개를 포함한다.
  const hash=digest(rgba.subarray(4*width*210,4*width*1950));
  if(byResult.has(log))assert.equal(hash,byResult.get(log));
  else byResult.set(log,hash);
}
assert.equal(new Set(byResult.values()).size,9);
console.log('iOS 대기와 중복 종료 · 6개 앱 24단계 · 기존 동작 5개 앱 25단계 · 빌드 분리 4개');
