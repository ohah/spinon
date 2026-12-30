// 이 AVD에서 빌드한 앱에만 입력을 보내고, 추가로 전달한 이벤트는 표면의 기록과 대조한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobileInput} from '../../record-host.mjs';
import {adb} from '../../../src/common.mjs';
import {digest} from '../../../src/graph-files.mjs';
import {sources,dexReport} from './sources.mjs';

const [dir,serial,bundler,suite]=process.argv.slice(2);
assert.equal(process.argv.length,6);
assert.ok(['path','queue'].includes(suite));
assert.match(serial,/^emulator-[0-9]+$/);
assert.ok(['vite','rspack'].includes(bundler));
const shell=(...args)=>execFileSync(adb,['-s',serial,'shell',...args],{encoding:'utf8',timeout:15000}).trim();
const prop=name=>shell('getprop',name);
assert.equal(prop('ro.kernel.qemu'),'1');
const device={release:prop('ro.build.version.release'),sdk:prop('ro.build.version.sdk'),abi:prop('ro.product.cpu.abi')};
const root=resolve(dir),project=join(root,'app'),steps=[],events=[];
mkdirSync(root,{mode:0o700});
mkdirSync(project);
for(const file of ['spinon.json','App.css','App.jsx']){
  copyFileSync(new URL((file==='App.jsx'?'':'../replace/')+file,import.meta.url),join(project,file));
}
const record={version:'0.1.0-draft',device,bundler,suite,sources:sources(),steps};
const save=()=>writeFileSync(join(root,'run.json'),JSON.stringify(record,null,2)+'\n');
const cli=fileURLToPath(new URL('../../../src/main.mjs',import.meta.url));
const flags=['--project',project,'--platform','android','--device',serial,'--json'];
const env={...process.env,SPINON_CLI_FRAME_PROBE:'1',SPINON_CLI_WEIGHTED_TASKS:'0',
  SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST:'1',SPINON_ENABLE_S08_ANDROID_MOTION_FIXTURE_TEST:suite==='path'?'1':'2'};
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
  const host=mobileInput('android',app,serial);
  const path=shell('pm','path',app).replace(/^package:/,'');
  assert.ok(path.startsWith('/data/app/')&&path.endsWith('/base.apk')&&path.includes(app));
  const apk=join(root,'installed.apk');
  execFileSync(adb,['-s',serial,'pull',path,apk],{stdio:'pipe',timeout:30000});
  record.apk=dexReport(apk);
  await until(()=>events.some(e=>e.type==='document-frame'));
  const load=name=>JSON.parse(shell('run-as',app,'cat','files/'+name));
  const actions=suite==='path'
    ?['start','inside','edge','across','vertical','diagonal','middle','later']
    :['start','cancel','multi','queue-pan','queue-cancel','queue-multi','fresh'];
  for(const [i,action] of actions.entries()){
    if(i){
      const {x,y,width,height}=steps[0].frame;
      const point=[x+width/2,y+height/2].map(Math.round);
      assert(point.every(p=>Number.isSafeInteger(p)&&p>0&&p<4096));
      host.tap(...point.map(String));
      await sleep(850);
    }
    const rows=await until(()=>{
      const all=host.observe('결과');
      return all.some(r=>r.label==='기록')&&all;
    });
    const buttons=rows.filter(r=>r.role==='android.widget.Button'&&r.enabled);
    assert.deepEqual(buttons.map(r=>r.label),['기록']);
    const labels=rows.filter(r=>r.label?.startsWith('결과 ')).map(r=>r.label);
    const {data}=JSON.parse(execFileSync(process.execPath,[cli,'inspect','tree',...flags,'--session',session],
      {encoding:'utf8',timeout:20000}));
    const {pid,frame,revision,source,sceneKey,scheduler}=data;
    const dump=shell('dumpsys','activity',app+'/dev.spinon.counter.SpinonActivity','spinon-taps');
    const match=dump.split(/\r?\n/).map(s=>s.trim()).filter(s=>s.startsWith('spinon-taps '));
    assert.equal(match.length,1);
    const prefix='spinon-taps '+pid+' ';
    assert.ok(match[0].startsWith(prefix));
    const png=join(root,action+'.png');
    host.capture(png);
    const step={action,frame:buttons[0].frame,labels,ui:JSON.parse(match[0].slice(prefix.length)),
      scene:{pid,frame,revision,source,sceneKey,scheduler},trace:load('trace.txt.frames'),
      buttons:data.nodes.filter(n=>n.tag==='button').map(n=>n.node),
      gesture:i?load('spinon-motion.json'):null,png:digest(readFileSync(png))};
    steps.push(step);
    save();
    if(i)assert.equal(step.gesture.name,action);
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
