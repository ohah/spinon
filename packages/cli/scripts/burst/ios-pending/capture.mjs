// 이 CLI가 설치한 전용 Simulator 앱과 같은 프로세스의 입력, 제출 및 접근성 트리를 읽는다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobileInput} from '../../record-host.mjs';
import {simctl} from '../../../src/common.mjs';
import {digest} from '../../../src/graph-files.mjs';
import {sources,binary} from './sources.mjs';

const [dir,serial,bundler,suite,socket]=process.argv.slice(2);
assert.equal(process.argv.length,7);
assert.match(serial,/^[0-9A-F]{8}(?:-[0-9A-F]{4}){3}-[0-9A-F]{12}$/i);
assert.ok(['queue','cancel'].includes(suite));
assert.ok(['vite','rspack'].includes(bundler));
assert.ok(process.env.SPINON_SIM_DEVICE_SET&&socket);
const root=resolve(dir),project=join(root,'app'),steps=[],events=[];
mkdirSync(root,{mode:0o700});
mkdirSync(project);
for(const file of ['spinon.json','App.css','App.jsx']){
  copyFileSync(new URL('../'+file,import.meta.url),join(project,file));
}
const record={version:'0.1.0-draft',bundler,suite,sources:sources(),steps};
const save=()=>writeFileSync(join(root,'run.json'),JSON.stringify(record,null,2)+'\n');
const cli=fileURLToPath(new URL('../../../src/main.mjs',import.meta.url));
const flags=['--project',project,'--platform','ios','--device',serial,'--json'];
const env={...process.env,SPINON_CLI_FRAME_PROBE:'1',SPINON_CLI_WEIGHTED_TASKS:'0',
  SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST:'1',SIMCTL_CHILD_SPINON_CLI_TAP_PROBE:'1',
  SIMCTL_CHILD_SPINON_S08_PENDING:suite};
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler],{env,stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
createInterface({input:child.stdout}).on('line',line=>{
  const {data,error}=JSON.parse(line);
  events.push(error?{type:'cli-error',code:error.code}:data);
});
async function until(fn,timeout=30000){
  const end=performance.now()+timeout;
  do {
    const result=fn();
    if(result)return result;
    if(child.exitCode!==null||events.some(e=>e.type.endsWith('-error')))break;
    await sleep(200);
  }while(performance.now()<end);
  assert.fail(JSON.stringify(events.slice(-3).map(e=>[e.type,e.code])));
}
try{
  const {app,session}=await until(()=>events.find(e=>e.type==='ready'),1200000);
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.equal(events.find(e=>e.type==='built').bundler,bundler);
  const host=mobileInput('ios',app,serial,socket);
  const {os_version,screen_dimensions}=host.device;
  record.device={os_version,screen_dimensions};
  const container=kind=>execFileSync('xcrun',[...simctl,'get_app_container',serial,app,kind],
    {encoding:'utf8',timeout:15000}).trim();
  const dataRoot=container('data');
  record.binary=binary(join(container('app'),'Spinon'));
  const load=name=>JSON.parse(readFileSync(join(dataRoot,name)));
  await until(()=>events.some(e=>e.type==='document-frame'));
  const actions=suite==='queue'?['start','plain','duplicates','fresh']:['start','hold','swipe','fresh'];
  const presses={start:'',plain:'AB',duplicates:'ABCD',hold:'ABC',swipe:'ABC',fresh:'D'};
  for(const action of actions){
    const points=Array.from(presses[action],label=>{
      const {x,y,width,height}=steps.at(-1).buttons.find(b=>b.label===label).frame;
      return [Math.round(x+width/2),Math.round(y+height/2)];
    });
    if(points.length){
      const script=fileURLToPath(new URL('send.py',import.meta.url));
      execFileSync(process.env.IDB_PYTHON||'python3',[script,socket,serial,action,JSON.stringify(points)],
        {timeout:20000,stdio:['ignore','inherit','inherit']});
      await sleep(1250);
    }
    const rows=await until(()=>{
      const all=host.observe(/^결과 /);
      return all.some(r=>r.label==='A')&&all;
    });
    const buttons=rows.filter(r=>r.role==='AXButton'&&r.enabled).map(({label,frame})=>({label,frame}));
    assert.deepEqual(buttons.map(r=>r.label),['A','B','C','D','E','L','R']);
    const labels=rows.filter(r=>r.label?.startsWith('결과 ')).map(r=>r.label);
    const {data}=JSON.parse(execFileSync(process.execPath,[cli,'inspect','tree',...flags,'--session',session],
      {encoding:'utf8',timeout:20000}));
    const {pid,frame,revision,source,sceneKey,scheduler}=data;
    const png=join(root,action+'.png');
    host.capture(png);
    const step={action,points,buttons,labels,ui:load('tmp/spinon-taps.json'),
      scene:{pid,frame,revision,source,sceneKey,scheduler},trace:load('Documents/trace.txt.frames'),
      nodes:data.nodes.filter(n=>n.tag==='button').map(n=>n.node),
      gesture:load('tmp/spinon-pending.json'),png:digest(readFileSync(png))};
    steps.push(step);
    save();
    console.log(action,labels,step.ui.attempts,step.ui.queued,step.ui.cleared,step.ui.taken,frame);
  }
  assert.ok(!events.some(e=>e.type.endsWith('-error')||e.type==='reloaded'));
}finally{
  if(child.exitCode===null&&!child.signalCode)child.kill('SIGINT');
  const [status]=await done;
  record.exit=status;
  record.published=events.filter(e=>e.type==='document-frame').map(e=>[e.generation,e.revision,e.frame,e.sceneKey?.sequence]);
  save();
  assert.equal(status,0);
}
