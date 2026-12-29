// 실제 앱 버튼과 GPU 제출의 명령 통계를 함께 수집한다. 전용 AVD에서만 실행한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobileInput} from '../record-host.mjs';
import {adb} from '../../src/common.mjs';
import {verifyPressure} from './verify-pressure.mjs';
import {digest} from '../../src/graph-files.mjs';

const [out,id,bundler,profile]=process.argv.slice(2);
assert.equal(process.argv.length,6);
assert.match(id,/^emulator-\d+$/);
assert(['vite','rspack'].includes(bundler)&&['strict','weighted'].includes(profile));
assert.equal(execFileSync(adb,['-s',id,'shell','getprop','ro.kernel.qemu'],{encoding:'utf8'}).trim(),'1');
const root=resolve(out),project=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(project);
const sources={};
for(const file of ['spinon.json','App.jsx','App.css']){
  const path=join(project,file);
  copyFileSync(new URL(file,import.meta.url),path);
  sources[file]=digest(readFileSync(path));
}
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const flags=['--project',project,'--platform','android','--device',id,'--json'];
const events=[],steps=[];
const hostSources=Object.fromEntries(['SpinonActivity.java','SpinonPendingTaps.java'].map(name=>
  [name,digest(readFileSync(new URL('../../native/'+name,import.meta.url)))]));
const record={hostSources,version:'0.1.0-draft',platform:'android',bundler,profile,sources,steps};
const save=()=>writeFileSync(join(root,'run.json'),JSON.stringify(record,null,2)+'\n');
const env={...process.env};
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

try {
  const {app,session}=await until('기동',()=>events.find(e=>e.type==='ready'),1200000);
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.equal(events.find(e=>e.type==='built').bundler,bundler);
  const host=mobileInput('android',app,id);
  await until('첫 제출',()=>events.find(e=>e.type==='document-frame'));
  const observe=()=>{
    const rows=host.observe('결과');
    const buttons=rows.filter(r=>r.role==='android.widget.Button'&&r.enabled);
    const labels=rows.filter(r=>r.label?.startsWith('결과 '));
    return {buttons,labels:labels.map(row=>row.label.slice(3))};
  };
  let previous;
  for(const [index,batch] of ['','ABCDE','LBCDE+A','B'].entries()){
    const step={batch,times:batch?inject(host,previous,batch):[]};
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
    const {data}=JSON.parse(execFileSync(process.execPath,
      [cli,'inspect','tree',...flags,'--session',session],{encoding:'utf8',timeout:20000}));
    const {pid,frame,revision,source,sceneKey,scheduler}=data;
    step.scene={pid,frame,revision,source,sceneKey,scheduler};
    // 앱의 개발용 dump에서 카운터 한 줄만 채택한다. 시스템 진단 본문은 저장하지 않는다.
    const response=host.android('dumpsys','activity',app+'/dev.spinon.counter.SpinonActivity','spinon-taps');
    const lines=response.split(/\r?\n/).map(s=>s.trim()).filter(s=>s.startsWith('spinon-taps '));
    assert.equal(lines.length,1,'개발 앱의 탭 통계가 한 줄이어야 합니다');
    const match=/^spinon-taps ([1-9]\d*) (\{.*\})$/.exec(lines[0]);
    assert(match&&match[1]===pid,'같은 앱 프로세스의 탭 통계가 필요합니다');
    step.ui={pid:match[1],...JSON.parse(match[2])};
    save();
    host.capture(join(root,index+'.png'));
    console.log(profile,bundler,index,result.labels[0],scheduler?.policy,scheduler?.commands.presented.accepted);
    assert.equal(scheduler?.policy,profile==='strict'?'strict-priority-fifo':'weighted-8-4-1-fifo');
    assert.deepEqual(result.labels,[['시작','ABCD','ABCDLA','ABCDLAB'][index]]);
    assert.equal(previous.length,7);
  }
  assert(!events.some(e=>e.type.endsWith('-error')||e.type==='reloaded'));
} finally {
  if(child.exitCode===null&&!child.signalCode)child.kill('SIGINT');
  const [status]=await done;
  record.exit=status;
  save();
  assert.equal(status,0);
}
verifyPressure(root,bundler,profile);
