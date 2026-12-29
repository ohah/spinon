import assert from 'node:assert/strict';
import {execFileSync,spawn,spawnSync} from 'node:child_process';
import {once} from 'node:events';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {adb,simctl} from '../../src/common.mjs';
import {simulator,emulator} from './host.mjs';

const [dir,platform,id,kind='full']=process.argv.slice(2);
const ios=platform==='ios',short=kind==='probe';
assert.ok((ios||platform==='android')&&(short||kind==='full'));
assert.match(id,ios?/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i:/^emulator-\d+$/);
if(ios){
  assert.ok(process.env.SPINON_SIM_DEVICE_SET);
  const apps=execFileSync('xcrun',[...simctl,'listapps',id],{encoding:'utf8'});
  assert.ok(!apps.includes('dev.spinon.preview.'));
} else {
  assert.equal(execFileSync(adb,['-s',id,'shell','getprop','ro.kernel.qemu'],{encoding:'utf8'}).trim(),'1');
}
const root=resolve(dir),project=join(root,'app'),file=join(project,'App.jsx');
mkdirSync(root,{mode:0o700});
cpSync(new URL('../rotation/app/',import.meta.url),project,{recursive:true});
const original=readFileSync(file,'utf8');
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const flags=['--project',project,'--platform',platform,'--device',id,'--json'];
const events=[],steps=[],scans=[];
const data={platform,kind,steps,scans,events};
if(process.env.SPINON_CLI_WEIGHTED_TASKS==='1')data.scheduler='weighted-8-4-1-fifo';
const save=()=>writeFileSync(join(root,'run.json'),JSON.stringify(data,null,2)+'\n');
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler','vite'],{stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
let info,host;
createInterface({input:child.stdout}).on('line',line=>{
  const value=JSON.parse(line).data;
  if(!value){
    const {error}=JSON.parse(line);
    if(error)console.error(error.code,error.details?.reason);
    return;
  }
  const {type,generation,code,file,line:row}=value;
  if(type==='ready') info=value;
  if(type!=='document-frame') events.push({type,generation,code,file,row});
});
async function until(label,fn,timeout=70000){
  const end=performance.now()+timeout;
  do {
    const value=fn();
    if(value)return value;
    if(child.exitCode!==null||child.signalCode)break;
    await sleep(300);
  } while(performance.now()<end);
  throw Error(label+' '+events.slice(-6).map(e=>e.type+'@'+e.generation).join(','));
}
const wait=(type,generation)=>until(type,()=>events.find(e=>e.type===type&&e.generation===generation));
function inspect(){
  const result=spawnSync(process.execPath,[cli,'inspect','tree',...flags,'--session',info.session],
    {encoding:'utf8',timeout:20000});
  if(result.status===8&&JSON.parse(result.stdout).error?.code==='STALE')return null;
  assert.equal(result.status,0);
  return JSON.parse(result.stdout).data;
}
const label=(screen,prefix)=>screen.labels.find(s=>s.startsWith(prefix));
function check(screen,phase,count){
  assert.equal(screen.phase,phase);
  assert.ok(screen.labels.includes('회전 시험'));
  assert.ok(screen.labels.includes('입력 '+[count,count,count].join(' ')),JSON.stringify(screen));
  assert.match(label(screen,'세션 '),/^세션 [0-9a-f]{8}$/);
  assert.match(label(screen,'활성 '),/^활성 \d+$/);
  const wide=!['portrait','recovered'].includes(phase);
  assert.equal(screen.width>screen.height,wide);
  assert.ok(Math.abs(screen.button-(wide?56:48)*(ios?1:2.625))<1);
}

try {
  const {app}=await until('기동',()=>info,1200000);
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  // 창 방향만 바뀌고 장면은 이전 방향일 수 있다. 화면 크기나 입력 결과 검사는 제출 후 한 번만 한다.
  let rotationFrame=0;
  async function submitted(wide,remember=false){
    const prior=steps.at(-1).scene;
    const tree=await until('회전 제출',()=>{
      const scene=inspect();
      if(!scene||scene.source!=='gpu-submit'||scene.generation!==prior.generation||
        scene.pid!==prior.pid||scene.frame<Math.max(prior.frame,rotationFrame)+(remember?0:1))return;
      const [width,height]=scene.viewport;
      if(wide?width>height:height>width)return scene;
    });
    rotationFrame=tree.frame;
  }
  host=ios?simulator(root,id,app):emulator(root,id,app,submitted);
  host.start?.();
  await until('첫 제출',inspect);
  const start=performance.now();
  async function sample(stage,generation,count,screens){
    const item={stage,screens};
    steps.push(item);
    save();
    const cycle=stage==='cycle';
    const last=screens.at(-1);
    assert.equal(screens.length,cycle?4:1);
    if(cycle){
      check(screens[0],'wide',count-4);
      check(screens[1],'pressed',count);
      check(screens[2],'active',count);
      assert.ok(+label(screens[2],'활성 ').slice(3)>+label(screens[1],'활성 ').slice(3));
    }
    check(last,stage==='tap'?'recovered':'portrait',count);
    const prev=steps.at(-2)?.scene;
    const tree=await until('제출',()=>{
      const t=inspect();
      return t&&t.generation===generation&&t.viewport[0]<t.viewport[1]&&
        (!cycle||t.frame>prev.frame)&&t;
    });
    const {pid,source,revision,frame,viewport,scale}=tree;
    assert.equal(source,'gpu-submit');
    assert.match(pid,/^\d+$/);
    const buttons=tree.nodes.filter(n=>n.tag==='button');
    assert.equal(buttons.length,1);
    const [{node,bounds,disabled}]=buttons;
    assert.equal(disabled,false);
    item.scene={pid,generation,revision,frame,viewport,scale,node,bounds};
    if(steps.length>1) assert.deepEqual(viewport,steps[0].scene.viewport);
    if(prev&&generation===prev.generation){
      assert.equal(pid,prev.pid);
      assert.equal(node,prev.node);
      assert.deepEqual(bounds,prev.bounds);
      for(const screen of screens)
        assert.equal(label(screen,'세션 '),label(steps.at(-2).screens.at(-1),'세션 '));
    }else if(prev){
      assert.notEqual(pid,prev.pid);
      assert.notEqual(label(last,'세션 '),label(steps.at(-2).screens.at(-1),'세션 '));
    }
    item.memory=host.memory(pid);
    if(!ios&&process.env.SPINON_E07_THREADS==='1')item.threadList=host.threadList(pid);
    for(const v of Object.values(item.memory))assert.ok(Number.isInteger(v)&&v>0);
    item.ms=Math.round(performance.now()-start);
    save();
    console.log(stage,steps.length,item.ms,item.memory.rssKiB,item.memory.threads);
  }
  const scan=stage=>{
    if(host.leaks)scans.push({stage,...host.leaks(steps.at(-1).scene.pid,stage)});
    save();
  };
  await sample('initial',1,0,[await host.read()]);
  host.capture(join(root,'initial.png'));
  scan('initial');
  const count=short?1:30;
  const begin=performance.now();
  for(let i=1;i<=count;i++){
    if(!short)await sleep(Math.max(0,begin+i*20000-9000-performance.now()));
    await sample('cycle',1,i*4,await host.cycle());
  }
  if(!short){
    await sleep(Math.max(0,begin+600000-performance.now()));
    await sample('end',1,count*4,[await host.read()]);
    assert.ok(steps.at(-1).ms-steps[0].ms>=600000);
  }
  host.capture(join(root,'end.png'));
  scan('end');
  assert.ok(!events.some(e=>e.type.endsWith('-error')||e.type==='reloaded'));
  writeFileSync(file,original+'<div>');
  assert.equal((await wait('build-error',1)).code,'BUILD');
  await sample('build-error',1,count*4,[await host.read()]);
  writeFileSync(file,original.replace('},10);','},11);'));
  await wait('submitted',2);
  await sample('fixed',2,0,[await host.read()]);
  writeFileSync(file,original.replace('\n',"\nthrow new Error('E07');\n"));
  const fault=await wait('runtime-error',3);
  assert.equal(fault.file,'App.jsx');
  assert.equal(fault.row,2);
  assert.equal(inspect(),null);
  writeFileSync(file,original);
  await wait('submitted',4);
  await sample('reloaded',4,0,[await host.read()]);
  await sample('tap',4,1,[await host.tap()]);
  host.capture(join(root,'recovered.png'));
  assert.deepEqual(events.filter(e=>e.type.endsWith('-error')).map(e=>e.type),['build-error','runtime-error']);
  assert.ok(!events.some(e=>e.generation===3&&e.type==='submitted'));
} finally {
  try {
    host?.restore?.();
    data.restored=true;
  } finally {
    if(child.exitCode===null&&!child.signalCode)child.kill('SIGINT');
    [data.exit]=await done;
    save();
    assert.equal(data.exit,0);
  }
}
