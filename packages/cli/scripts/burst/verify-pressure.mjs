import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';
import {decodeScheduler} from '../../src/inspect-scheduler.mjs';

const sources=Object.fromEntries(['spinon.json','App.jsx','App.css'].map(name=>
  [name,digest(readFileSync(new URL(name,import.meta.url)))]));
const inputs=['','ABCDE','LBCDE+A','B'];
const results=['시작','ABCD','ABCDLA','ABCDLAB'];
const clicks=[0,4,6,7];
const positive=n=>Number.isSafeInteger(n)&&n>0;

function checkTimes(index,times){
  assert.equal(times.length,2*inputs[index].replace('+','').length);
  if(!index)return;
  assert.equal(times[0],0);
  assert(times.every((n,i)=>Number.isSafeInteger(n)&&n>=0&&n%10===0&&(!i||times[i-1]<=n)));
  // /proc/uptime의 표본 간격 10ms를 고려해 경계에 걸친 시도는 받지 않는다.
  if(index<=2)assert(times[9]+10<240);
  if(index===2){
    assert(times[10]-times[9]-10>500);
    assert(times.at(-1)+10<800);
  }
}

function verify(run,bundler,profile,platform){
  assert.equal(run.version,'0.1.0-draft');
  assert.equal(run.platform,platform);
  assert.equal(run.bundler,bundler);
  assert.equal(run.profile,profile);
  assert.equal(run.exit,0);
  assert.deepEqual(run.sources,sources);
  assert.deepEqual(run.steps.map(step=>step.batch),inputs);
  const first=run.steps[0];
  assert.deepEqual(first.buttons.map(b=>b.label),['A','B','C','D','E','L','R']);
  for(const {frame} of first.buttons){
    assert([frame.width,frame.height,frame.x,frame.y].every(n=>
      platform==='ios'?Number.isFinite(n)&&n>0:positive(n)));
  }
  let previous;
  const weighted=profile==='weighted';
  for(const [index,{times,labels,buttons,scene}] of run.steps.entries()){
    if(platform==='ios'){
      // HID 스트림을 실행한 한 프로세스의 전체 소요 시간이다. 개별 탭 시각으로 보지 않는다.
      assert.equal(times.length,index?1:0);
      if(index)assert(positive(times[0])&&times[0]>=[0,140,690,16][index]);
    }else checkTimes(index,times);
    assert.deepEqual(labels,[results[index]]);
    assert.deepEqual(buttons,first.buttons);
    assert.equal(scene.source,'gpu-submit');
    assert.match(scene.pid,/^[1-9]\d*$/);
    assert(positive(scene.revision)&&positive(scene.frame));
    assert(positive(scene.sceneKey.generation)&&positive(scene.sceneKey.document)&&positive(scene.sceneKey.sequence));
    if(previous){
      assert.equal(scene.pid,previous.pid);
      assert.equal(scene.sceneKey.generation,previous.sceneKey.generation);
      assert(scene.frame>previous.frame&&scene.revision>previous.revision);
      assert(scene.sceneKey.document>previous.sceneKey.document);
      assert(scene.sceneKey.sequence>previous.sceneKey.sequence);
      assert(scene.scheduler.selected.timer>=previous.scheduler.selected.timer);
    }
    const {policy,...sample}=scene.scheduler;
    assert.equal(policy,weighted?'weighted-8-4-1-fifo':'strict-priority-fifo');
    assert.deepEqual(decodeScheduler([weighted,sample]),scene.scheduler);
    assert.equal(sample.stopped,false);
    assert.deepEqual(sample.depth,[0,0,0]);
    assert.equal(sample.peak,1);
    for(const [name,counters] of Object.entries(sample.commands)){
      const count=name==='script'?1:name==='presented'?clicks[index]:0;
      assert.deepEqual(counters,{accepted:count,removed:count,failed:0,full:0});
    }
    previous=scene;
  }
}

export function verifyPressure(folder,bundler,profile,platform='android'){
  assert(['ios','android'].includes(platform));
  assert(['vite','rspack'].includes(bundler)&&['strict','weighted'].includes(profile));
  const data=JSON.parse(readFileSync(join(folder,'run.json')));
  verify(data,bundler,profile,platform);
  for(let step=0;step<4;step++){
    assert.equal(readFileSync(join(folder,step+'.png')).subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
  for(const alter of [
    steps=>{steps[1].batch='ABCED';},
    steps=>{if(platform==='ios')steps[2].times[0]=689;else steps[2].times[10]=steps[2].times[9]+500;},
    steps=>{if(platform==='ios')steps[1].times.push(1);else steps[2].times[11]=800;},
    steps=>{steps[3].scene.pid='0';},
    steps=>{steps[1].scene.frame=steps[0].scene.frame;},
    steps=>{steps[2].scene.sceneKey.generation++;},
    steps=>{steps[2].buttons[0].frame.y++;},
    steps=>{steps[2].labels[0]='ABCDLE';},
    steps=>{steps[2].scene.scheduler.policy='other';},
    steps=>{steps[1].scene.scheduler.commands.presented.full++;},
    steps=>{
      const value=steps[2].scene.scheduler.commands.presented;
      value.accepted++;
      value.removed++;
    },
    steps=>{steps[3].scene.scheduler.depth[0]=1;},
  ]){
    const copy=structuredClone(data);
    alter(copy.steps);
    assert.throws(()=>verify(copy,bundler,profile,platform),assert.AssertionError);
  }
  console.log(profile,bundler,'입력 명령 12건, 클릭과 JS 수락 7건, 변경한 기록 12건 거절');
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  assert.equal(process.argv.length,3);
  for(const profile of ['strict','weighted'])for(const bundler of ['vite','rspack']){
    verifyPressure(join(process.argv[2],profile+'-'+bundler),bundler,profile);
  }
}
