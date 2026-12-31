// 결과 기록의 순서에 맞추지 않고, 시험 입력과 각 작업의 제출 수에서 기대값을 만든다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../../src/graph-files.mjs';
import {decodeRgbaPng} from '../../../../../tools/css-reference/read-png-rgba.mjs';
import {attachArchive,previousCollector,recordedHost} from '../../burst/recorded-host.mjs';

assert.ok(process.argv.length===3||(process.argv.length===4&&process.argv[3]==='--recorded'));
const dir=process.argv[2];
const reference=process.argv[3]?attachArchive:dir;
const source=file=>readFileSync(new URL(file,import.meta.url));
const expected=JSON.parse(source('expected.json'));
const json=(...names)=>JSON.parse(readFileSync(join(dir,...names)));
const host='../../../native/SpinonActivity.java',native='../../../native/android.cc';
const originals={
  [host]:'1beb46a8ea593072d6fce79cbaed88c09e2097ccf56cffc3a3fd23831ceed4b0',
  [native]:'0050a518b4954c5398876a2a6a7cddcc27ac164cd26526b4858ca16ee9532ccf',
};
const inputs=Object.fromEntries(['expected.json','App.jsx','spinon.json','AttachCheck.java','capture.mjs',
  '../../../examples/native/App.css',host,native].map(name=>[name,digest(source(name))]));
for(const file of [host,native])assert.notEqual(inputs[file],originals[file]);
inputs[host]=recordedHost(reference,'android',inputs[host]);
const sha=/^[0-9a-f]{64}$/;
const buttons=new Map();

// 같은 UI 작업에서 시작한 두 연결 중 앞선 것은 성공해도 응답을 적용할 수 없다.
function check(run,before,initial=false){
  const {path,steps}=run;
  const normal=path==='normal',destroyed=path==='destroyed',late=path==='late';
  const extra=Number(path==='superseded');
  const failed=!normal&&!destroyed;
  const epoch=4+extra+Number(destroyed);
  // 최초 3개 경로와 확장한 5개 경로의 수정 전 실패에서 관찰된 순번 차이도 고정한다.
  const additional=Number(before&&!initial&&path==='failed');
  const recovered=6+extra+additional;
  const frames=before?2+Number(destroyed):2+Number(normal);
  assert.deepEqual([run.width,run.height],[1080,2209]);
  assert.deepEqual(run.errors,failed?['WGPU 표면 크기는 0보다 커야 합니다']:[]);
  assert.deepEqual(steps.map(s=>s.step),expected.steps);
  function state(i,epoch,revision,frames,ready,pending,name){
    const button=name?{name,node:10}:{};
    assert.deepEqual(steps[i],{step:expected.steps[i],active:true,valid:true,epoch,revision,
      attached:frames!==0,frames,ready,elements:name?1:0,
      filePending:pending,file:pending,camera:pending?2:0,...button},path+' '+expected.steps[i]);
  }
  state(0,1,1,1,true,false,'0 -');
  state(1,2,2,1,true,false,'1 -');
  state(2,3,2,0,false,!late,'1 -');
  state(3,epoch,2,before&&!destroyed?2:0,false,!before,'1 -');
  if(normal)state(4,epoch,5,2,true,false,expected.afterRecovery);
  if(destroyed)state(4,epoch,2,0,false,!before,'1 -');
  if(failed)state(4,epoch,(before?5:3)+extra+additional,before?2:0,false,!before,null);
  state(5,epoch+1,recovered,frames,true,false,expected.afterRecovery);
  state(6,epoch+2,recovered,before?frames:0,false,false,expected.afterRecovery);
  state(7,epoch+2,recovered+1,frames+Number(!before),true,false,expected.afterRecovery);
  state(8,epoch+3,recovered+2,frames+Number(!before),true,false,expected.afterNewTap);
}

function home(folder,app){
  const run=json(folder,'home','home.json');
  assert.deepEqual(run.app,app);
  assert.equal(run.driver,digest(source('home.mjs')));
  assert.equal(run.ui,resolve(reference)===attachArchive?previousCollector:digest(source('../../record-host.mjs')));
  assert.deepEqual(run.steps.map(s=>s.name),['start','pressed','home','returned','fresh']);
  const {processId}=run.steps[0];
  assert.match(processId,/^[1-9][0-9]*$/);
  const frame={x:74,y:202,width:693,height:136};
  for(const [i,step] of run.steps.entries()){
    const {name}=step;
    if(i===2){
      assert.deepEqual(step,{name,processId,focused:false,point:null});
      continue;
    }
    const label=[0,1,null,1,2][i]+' -';
    const point=i===1||i===4?[421,270]:null;
    const bytes=readFileSync(join(dir,folder,'home',name+'.png'));
    assert.deepEqual(step,{name,processId,focused:true,point,png:digest(bytes),
      button:{role:'android.widget.Button',label,value:'',enabled:true,frame}});
    const {width,height,rgba}=decodeRgbaPng(bytes);
    assert.deepEqual([width,height],[1080,2400]);
    const rows=[];
    for(let y=frame.y;y<frame.y+frame.height;y++){
      const offset=4*(width*y+frame.x);
      rows.push(rgba.subarray(offset,offset+4*frame.width));
    }
    const hash=digest(Buffer.concat(rows));
    if(buttons.has(label))assert.equal(buttons.get(label),hash);
    else buttons.set(label,hash);
  }
}

function verify(){
  const results=[];
  for(const folder of ['before','vite','rspack']){
    const run=json(folder,'run.json'),before=folder==='before';
    assert.equal(run.version,expected.version);
    assert.equal(run.bundler,before?'vite':folder);
    assert.deepEqual(run.environment,{api:'37',os:'17',abi:'arm64-v8a'});
    assert.deepEqual(run.inputs,before?{...inputs,...originals}:inputs);
    for(const name of ['dex','native','manifest'])assert.match(run.app[name],sha);
    assert.deepEqual(run.app,run.target);
    assert.match(run.test.dex,sha);
    assert.notEqual(run.test.dex,run.app.dex);
    assert.deepEqual(run.runs.map(r=>r.path),expected.paths);
    for(const item of run.runs)check(item,before);
    if(!before)home(folder,run.app);
    results.push(run);
  }
  const [before,vite,rspack]=results;
  const initial=json('before','initial.json');
  assert.deepEqual(initial.environment,before.environment);
  assert.equal(initial.version,expected.version);
  assert.equal(initial.bundler,'vite');
  assert.deepEqual(initial.inputs,{...before.inputs,
    'expected.json':'bccf263bb4ae3fa8102c91ffcb402c5b4d81504207c24b8b5f1adbdfd65c936f',
    'AttachCheck.java':'e338fca901c94aacfb3f4ed97f1bfb904f7cca29178291f89bb318436aa78247'});
  assert.equal(initial.test.dex,'6e55223c4d4d9ed6d88ad06bba63abac0aaad41af40d868a9010a49479d3953c');
  assert.deepEqual(initial.app,initial.target);
  assert.equal(initial.app.native,before.app.native);
  assert.equal(initial.app.dex,before.app.dex);
  assert.deepEqual(initial.runs.map(r=>r.path),expected.paths.slice(0,3));
  for(const item of initial.runs)check(item,true,true);
  assert.notEqual(before.app.dex,vite.app.dex);
  assert.equal(vite.app.dex,rspack.app.dex);
  assert.deepEqual(vite.test,before.test);
  assert.deepEqual(rspack.test,before.test);
  assert.deepEqual(vite.runs,rspack.runs);
  assert.equal(new Set(results.map(r=>r.app.native)).size,3);
  assert.equal(new Set(buttons.values()).size,3);
  console.log('Android 최초 대조 27단계, 연결 순서 15회 135단계와 원본 앱 Home 복귀 10단계 · 버튼 이미지 8장 일치');
}

try{
  verify();
}catch(error){
  if(!(error instanceof assert.AssertionError))throw error;
  // 기록 불일치는 예상한 실패다. 진단을 보존하고 Node가 남은 작업을 마친 뒤 종료하게 한다.
  console.error(error);
  process.exitCode=1;
}
