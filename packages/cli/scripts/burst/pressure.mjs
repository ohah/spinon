// 실제 앱 버튼과 GPU 제출의 명령 통계를 함께 수집한다. 전용 AVD와 iOS Simulator에서만 실행한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {application,reasonProfiles,renderSources,sizeSources,windowInput,windowProfiles} from './replace/inputs.mjs';
import {replacement} from './replace/run.mjs';
import {mobileInput} from '../record-host.mjs';
import {adb,simctl} from '../../src/common.mjs';
import {verifyTaps} from './verify-taps.mjs';
import {digest} from '../../src/graph-files.mjs';

const [out,id,bundler,profile,socket]=process.argv.slice(2);
const ios=socket!==undefined;
const platform=ios?'ios':'android';
assert.equal(process.argv.length,ios?7:6);
if(ios){
  assert.match(id,/^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/i);
  assert(socket.trim());
}else assert.match(id,/^emulator-\d+$/);
const cancel=profile==='cancel';
const boundary=windowProfiles.includes(profile);
const changing=boundary||cancel||profile==='pan'||reasonProfiles.includes(profile);
assert(['vite','rspack'].includes(bundler)&&(changing||['strict','weighted'].includes(profile)));
if(!ios)assert.equal(execFileSync(adb,['-s',id,'shell','getprop','ro.kernel.qemu'],{encoding:'utf8'}).trim(),'1');
const root=resolve(out),project=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(project);
const sources={};
for(const file of ['spinon.json','App.jsx','App.css']){
  const path=join(project,file);
  if(boundary)writeFileSync(path,windowInput(profile,file));
  else copyFileSync(new URL(changing?'replace/'+application(profile,file):file,import.meta.url),path);
  sources[file]=digest(readFileSync(path));
}
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const flags=['--project',project,'--platform',platform,'--device',id,'--json'];
const events=[],steps=[];
const hostSources=Object.fromEntries((ios?['ios.mm','ios_taps.h']:['SpinonActivity.java','SpinonPendingTaps.java']).map(name=>
  [name,digest(readFileSync(new URL('../../native/'+name,import.meta.url)))]));
if(changing)Object.assign(hostSources,renderSources());
if(boundary)Object.assign(hostSources,sizeSources());
if(cancel){
  const file=ios?'Touch.mm':'CancelTestSurface.java';
  hostSources[file]=digest(readFileSync(new URL('cancel/'+file,import.meta.url)));
}
const record={hostSources,version:'0.1.0-draft',platform,bundler,profile,sources,steps};
const save=()=>writeFileSync(join(root,'run.json'),JSON.stringify(record,null,2)+'\n');
const env={...process.env};
if(changing)env.SPINON_CLI_FRAME_PROBE='1';
env.SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST=cancel&&ios?'1':'0';
env.SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST=cancel&&!ios?'1':'0';
if(ios)env.SIMCTL_CHILD_SPINON_CLI_TAP_PROBE='1';
if(profile==='weighted')env.SPINON_CLI_WEIGHTED_TASKS='1';
else delete env.SPINON_CLI_WEIGHTED_TASKS;
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler],{env,stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
createInterface({input:child.stdout}).on('line',line=>{
  const {data,error}=JSON.parse(line);
  if(data)events.push(data);
  if(error)events.push({type:'cli-error',code:error.code});
});
async function until(label,fn,timeout=40000){
  const end=performance.now()+timeout;
  do {
    const value=fn();
    if(value)return value;
    if(child.exitCode!==null||events.some(e=>e.type.endsWith('-error')))break;
    await sleep(250);
  }while(performance.now()<end);
  assert.fail(label+' '+events.slice(-4).map(e=>e.type).join(','));
}

// 모든 명령과 시간 표본은 같은 기기 셸에서 얻는다. 좌표를 검증한 뒤 정수만 사용한다.
function inject(host,buttons,batch){
  const commands=['set -e'];
  const stamp='read t rest < /proc/uptime && echo "$t"';
  for(const name of batch){
    if(name==='+'){commands.push('sleep 0.54');continue;}
    const {x,y,width,height}=buttons.find(r=>r.label===name).frame;
    const point=[x+width/2,y+height/2].map(Math.round);
    assert(point.every(n=>Number.isSafeInteger(n)&&n>0));
    commands.push(stamp,'input tap '+point.join(' '),stamp);
  }
  const times=host.android(commands.join('; ')).split(/\s+/).map(n=>Math.round(Number(n)*1000));
  assert(times.length===batch.replace('+','').length*2&&times.every(Number.isSafeInteger));
  return times.map(n=>n-times[0]);
}

function sendTaps(buttons,batch) {
  assert.deepEqual(buttons.map(row=>row.label),['A','B','C','D','E','L','R']);
  const points=Array.from(batch.replace('+',''),name=>{
    const {x,y,width,height}=buttons.find(r=>r.label===name).frame;
    return [Math.round(x+width/2),Math.round(y+height/2)];
  });
  const script=fileURLToPath(new URL('tap-stream.py',import.meta.url));
  const ms=execFileSync(process.env.IDB_PYTHON||'python3',[script,socket,id,batch,JSON.stringify(points)],
    {encoding:'utf8',timeout:15000}).trim();
  assert.match(ms,/^\d+$/);
  return [Number(ms)];
}

function frameSample(host,app,data) {
  let raw;
  if (ios) {
    const root=execFileSync('xcrun',[...simctl,'get_app_container',id,app,'data'],
      {encoding:'utf8',timeout:10000}).trim();
    raw=readFileSync(join(root,'Documents','trace.txt.frames'),'utf8');
  } else {
    raw=host.android('run-as',app,'head','-c','4097','files/trace.txt.frames');
  }
  assert(Buffer.byteLength(raw)<=4096);
  const buttons=data.nodes.filter(n=>n.tag==='button').map(n=>n.node);
  return {buttons,trace:JSON.parse(raw)};
}

function readTaps(host,app,pid) {
  if (ios) {
    const container=execFileSync('xcrun',[...simctl,'get_app_container',id,app,'data'],
      {encoding:'utf8',timeout:10000}).trim();
    const ui=JSON.parse(readFileSync(join(container,'tmp','spinon-taps.json'),'utf8'));
    assert.equal(ui.pid,pid);
    return ui;
  }
  // 앱의 개발용 dump에서 카운터 한 줄만 채택한다. 시스템 진단 본문은 저장하지 않는다.
  const response=host.android('dumpsys','activity',app+'/dev.spinon.counter.SpinonActivity','spinon-taps');
  const lines=response.split(/\r?\n/).map(s=>s.trim()).filter(s=>s.startsWith('spinon-taps '));
  assert.equal(lines.length,1,'개발 앱의 탭 통계가 한 줄이어야 합니다');
  const match=/^spinon-taps ([1-9]\d*) (\{.*\})$/.exec(lines[0]);
  assert(match&&match[1]===pid,'같은 앱 프로세스의 탭 통계가 필요합니다');
  return {pid:match[1],...JSON.parse(match[2])};
}

try {
  const {app,session}=await until('기동',()=>events.find(e=>e.type==='ready'),1200000);
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.equal(events.find(e=>e.type==='built').bundler,bundler);
  const host=mobileInput(platform,app,id,socket);
  await until('첫 제출',()=>events.find(e=>e.type==='document-frame'));
  const observe=()=>{
    const rows=host.observe(ios?/^결과 /:'결과');
    const buttons=rows.filter(r=>r.role===(ios?'AXButton':'android.widget.Button')&&r.enabled);
    const labels=rows.filter(r=>r.label?.startsWith('결과 '));
    return {buttons,labels:labels.map(row=>row.label.slice(3))};
  };
  function inspect(step){
    const {data}=JSON.parse(execFileSync(process.execPath,
      [cli,'inspect','tree',...flags,'--session',session],{encoding:'utf8',timeout:20000}));
    const {pid,frame,revision,source,sceneKey,scheduler}=data;
    step.scene={pid,frame,revision,source,sceneKey,scheduler};
    if(boundary){
      step.scene.sceneSize=data.sceneSize;
      step.inspectedNodes=data.nodes.length;
    }
    step.ui=readTaps(host,app,pid);
    if(cancel&&!ios){
      const raw=host.android('run-as',app,'head','-c','1025','files/spinon-cancel.json');
      assert(Buffer.byteLength(raw)<=1024);
      step.gesture=JSON.parse(raw);
    }else if(cancel){
      const base=execFileSync('xcrun',[...simctl,'get_app_container',id,app,'data'],{encoding:'utf8',timeout:10000}).trim();
      step.gesture=JSON.parse(readFileSync(join(base,'tmp','spinon-cancel.json'),'utf8'));
    }
    if(env.SPINON_CLI_FRAME_PROBE==='1')step.frames=frameSample(host,app,data);
  }
  if(changing){
    await replacement({root,profile,host,id,socket,observe,until,inspect,steps,save});
  }else{
    let previous;
    for(const [index,batch] of ['','ABCDE','LBCDE+A','B'].entries()){
      const step={batch,times:!batch?[]:ios?sendTaps(previous,batch):inject(host,previous,batch)};
      steps.push(step);
      save();
      if(batch)await sleep(1500);
      const result=batch?observe():await until('첫 UI',()=>{
        const state=observe();
        return state.buttons.length===7&&state.labels.length===1&&state;
      });
      previous=result.buttons;
      step.labels=result.labels;
      step.buttons=previous.map(({label,frame})=>({label,frame}));
      inspect(step);
      save();
      host.capture(join(root,index+'.png'));
      const {scheduler}=step.scene;
      console.log(profile,bundler,index,result.labels[0],scheduler?.policy,scheduler?.commands.presented.accepted);
      assert.equal(scheduler?.policy,profile==='strict'?'strict-priority-fifo':'weighted-8-4-1-fifo');
      assert.deepEqual(result.labels,[['시작','ABCD','ABCDLA','ABCDLAB'][index]]);
      assert.equal(previous.length,7);
    }
  }
  assert(!events.some(e=>e.type.endsWith('-error')||e.type==='reloaded'));
} finally {
  if(child.exitCode===null&&!child.signalCode)child.kill('SIGINT');
  const [status]=await done;
  if(boundary||(cancel&&!ios)||reasonProfiles.includes(profile))record.published=events.filter(e=>e.type==='document-frame').map(e=>
    [e.generation,e.revision,e.frame,e.sceneKey?.sequence]);
  record.exit=status;
  save();
  assert.equal(status,0);
}
if(!changing)verifyTaps(root,bundler,profile,platform);
