// 독립적으로 지정한 경로와 제출 결과를 한 프로세스 안에서 단계별로 대조한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../../src/graph-files.mjs';
import {decodeRgbaPng} from '../../../../../tools/css-reference/read-png-rgba.mjs';
import {sources} from './sources.mjs';
import {motionArchive,recordedControls,recordedHost,recordedTapHistory} from '../recorded-host.mjs';
import {verifyReplacement} from '../replace/verify.mjs';

assert.ok(process.argv.length===3||(process.argv.length===4&&process.argv[3]==='--recorded'));
const base=process.argv[2];
const reference=process.argv[3]?motionArchive:base;
const json=path=>JSON.parse(readFileSync(join(base,path)));
const path=['start','inside','edge','across','vertical','diagonal','middle','later'];
const queue=['start','cancel','multi','queue-pan','queue-cancel','queue-multi','fresh'];
const activity='Ldev/spinon/counter/SpinonActivity;';
const motion=[activity,'Ldev/spinon/counter/MotionTestSurface;','spinon-motion.json'];
const host='../../../native/SpinonActivity.java';
const original='0c7c726d0ba5b5d7e3ead2d7f8785d299227802e0011ee078e2ed4e4c9e891fb';
const live=sources();
live['controls.rs']=recordedControls(reference,'android',live['controls.rs']);
live['tap_history.rs']=recordedTapHistory(reference,'android',live['tap_history.rs']);
assert.notEqual(live[host],original);
const sha=/^[0-9a-f]{64}$/;
function apk(record,found){
  assert.match(record.sha256,sha);
  assert.match(record.dex,sha);
  assert.deepEqual(record.found,found);
}
const isolation=json('isolation.json');
assert.deepEqual(Object.keys(isolation),['product','preview','probe','cancel']);
for(const [name,flags] of Object.entries({
  product:[false,'1','1','1'],preview:[true,'0','1','2'],probe:[true,'1','0','1'],cancel:[true,'1','1','0']
})){
  const {dev,probe,cancel,motion,apk:report}=isolation[name];
  assert.deepEqual([dev,probe,cancel,motion],flags);
  apk(report,name==='cancel'?[activity,'Ldev/spinon/counter/CancelTestSurface;']:[activity]);
}

// 표면에 보낸 좌표는 버튼 중앙 기준의 기기 픽셀이다. 마지막 좌표는 모두 원점이다.
const zero=[0,0];
const histories={
  inside:[[20,0]],edge:[[-21,0]],across:[[22,0]],vertical:[[0,-22]],diagonal:[[15.75,15.75]],
  middle:[[1,0],[-22,0],[0,1]],later:[[22,0]],'queue-pan':[[22,0]]
};
function checkGesture(step,pid,i,shown,previousDown,before){
  const name=step.action;
  const events=[];
  let state=[shown,previousDown,0,0];
  function add(from,action,tracking,pending,samples=[zero]){
    const multi=action===5||action===6;
    const after=[shown,shown,tracking,pending];
    events.push({from,action,index:multi?1:0,pointers:multi?2:1,cancelled:action===3||action===6,
      samples,before:state,handled:true,after});
    state=after;
  }
  const queued=name.startsWith('queue-');
  add('os',0,1,0);
  if(queued){
    add('os',1,0,0);
    add('fixture',0,1,0);
    add('fixture',1,0,1);
    add('fixture',0,1,1);
  }
  const pending=Number(before&&name==='queue-pan');
  const history=histories[name];
  if(history){
    add('fixture',2,1,pending,[zero,...history,zero]);
    if(name==='later')add('fixture',2,1,0,[zero,[1,0],zero]);
  }else if(name.endsWith('cancel')){
    add('fixture',3,0,0);
  }else if(name.endsWith('multi')){
    add('fixture',5,0,0);
    add('fixture',6,0,0);
  }else assert.equal(name,'fresh');
  add(queued?'fixture':'os',1,0,pending);
  if(['cancel','later','fresh'].includes(name))add('fixture',1,0,0);
  assert.deepEqual(step.gesture,{pid,step:i,name,limit:21,events});
  return queued||name==='fresh'||!!history&&(before||history.every(([x,y])=>Math.hypot(x,y)<=21));
}

// 세션 관찰은 중간 제출을 건너뛸 수 있다. 실제 제출 순서는 표면의 추적으로 비교한다.
function checkPublished(rows){
  let last=0;
  for(const [i,row] of rows.entries()){
    const frame=row[2];
    assert.deepEqual(row,[1,i+1,frame,frame+1]);
    assert.ok(Number.isSafeInteger(frame)&&(frame===last+1||(frame===last+2&&last%2===1)));
    last=frame;
  }
}

function checkScheduler(scheduler,count){
  assert.equal(scheduler.version,'0.1.0-draft');
  assert.equal(scheduler.policy,'strict-priority-fifo');
  assert.equal(scheduler.capacity,64);
  assert.equal(scheduler.peak,1);
  assert.equal(scheduler.stopped,false);
  assert.deepEqual(scheduler.depth,[0,0,0]);
  assert.deepEqual(scheduler.selected,{frame:0,network:0,settings:0,timer:count+1});
  const commands=['button','external','modules','presented','script','snapshot','style','text','viewport'];
  assert.deepEqual(Object.keys(scheduler.commands).sort(),commands);
  for(const name of commands){
    const accepted=name==='script'?1:name==='presented'?count:0;
    assert.deepEqual(scheduler.commands[name],{accepted,removed:accepted,full:0,failed:0});
  }
}

const pictures=[];
function verify(folder,suite){
  const before=folder==='before';
  const dir=join(folder,suite),run=json(join(dir,'run.json'));
  assert.equal(run.version,'0.1.0-draft');
  assert.equal(run.bundler,before?'vite':folder);
  assert.equal(run.suite,suite);
  assert.equal(run.exit,0);
  assert.deepEqual(run.device,{release:'17',sdk:'37',abi:'arm64-v8a'});
  const recorded=before?original:recordedHost(join(reference,dir),'android',live[host]);
  assert.deepEqual(run.sources,{...live,[host]:recorded});
  apk(run.apk,motion);
  checkPublished(run.published);
  assert.deepEqual(run.steps.map(s=>s.action),suite==='path'?path:queue);
  const {pid}=run.steps[0].scene;
  assert.match(pid,/^[1-9][0-9]*$/);
  let count=0,shown=1,down=0,cleared=0,taken=0;
  const frames=[[1,1]];
  for(const [i,step] of run.steps.entries()){
    const {action,scene}=step;
    if(i===0)assert.equal(step.gesture,null);
    else{
      const hit=checkGesture(step,pid,i,shown,down,before);
      down=shown;
      if(hit){
        // 호출을 선택한 장면과 다음 복원 제출을 둘 다 보존한다.
        const selection=count+2,frame=2*count+2;
        frames.push([1,frame,shown,shown,frame,1,selection,selection,12],[1,frame+1]);
        count++;
        shown+=2;
      }
      if(action.startsWith('queue-'))cleared++;
      if(before&&action==='queue-pan'){
        taken++;
        shown++;
      }
    }
    const queued=cleared+taken;
    assert.deepEqual(step.ui,{attempts:count+queued,direct:count,unavailable:0,
      queued,full:0,expired:0,stale:0,cleared,taken,depth:0,peak:taken?2:Number(cleared>0)});
    const trace=[Number(pid),false,frames];
    if(taken)trace.push([[2,1,2,-9]]);
    assert.deepEqual(step.trace,trace);
    assert.deepEqual(step.labels,['결과 '+count]);
    assert.deepEqual(step.frame,{x:225,y:800,width:630,height:252});
    assert.deepEqual(step.buttons,[12]);
    assert.equal(scene.pid,pid);
    assert.equal(scene.source,'gpu-submit');
    assert.equal(scene.frame,frames.length);
    assert.deepEqual(scene.sceneKey,{generation:1,document:count+2,render:count+2,style:count*2,
      environment:0,intrinsicSize:0,scroll:0,sequence:frames.length+1});
    checkScheduler(scene.scheduler,count);
    assert.deepEqual(run.published[scene.revision-1],[1,scene.revision,scene.frame,scene.sceneKey.sequence]);
    const bytes=readFileSync(join(base,dir,action+'.png'));
    assert.equal(digest(bytes),step.png);
    pictures.push({bytes,count});
  }
  assert.equal(run.published.length,run.steps.at(-1).scene.revision);
  return run.apk.dex;
}

const cuts=new Set();
for(const suite of ['path','queue']){
  cuts.add(verify('before',suite));
  const dex=verify('vite',suite);
  assert.equal(verify('rspack',suite),dex);
  cuts.add(dex);
}
assert.equal(cuts.size,4);
// 기존 adb 입력 경로로 전송한 취소와 실제 이동도 현재 앱의 복원 제출과 대조한다.
for(const bundler of ['vite','rspack']){
  for(const profile of ['cancel','pan']){
    const result=verifyReplacement(join(base,bundler,profile),bundler,profile,'android',
      join(reference,bundler,profile));
    assert.equal(result.steps,5);
    assert.equal(result.controls,profile==='cancel'?33:12);
  }
}
const content=new Map();
for(const {bytes,count} of pictures){
  const {width,height,rgba}=decodeRgbaPng(bytes);
  assert.deepEqual([width,height],[1080,2400]);
  // 상태 표시줄은 제외하고 결과 문구와 버튼을 포함한 앱 영역을 비교한다.
  const hash=digest(rgba.subarray(4*width*106,4*width*1160));
  if(content.has(count))assert.equal(hash,content.get(count));
  else content.set(count,hash);
}
assert.equal(new Set(content.values()).size,8);
console.log('Android 왕복 이동과 보류 취소 · 앱 6개 · 화면 '+pictures.length+'개 · APK 분리 대조 4개 · 기존 입력 앱 4개 20단계');
