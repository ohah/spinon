// 전용 AVD 또는 Simulator에만 설치하고 시험한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobileInput} from './record-host.mjs';
import {simctl} from '../src/common.mjs';

const [dir,bundler,platform,id]=process.argv.slice(2);
const apple=platform==='ios';
assert.ok(dir && ['vite','rspack'].includes(bundler) && (apple || platform==='android'));
assert.match(id,apple?/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i:/^emulator-\d+$/);
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const root=resolve(dir),project=join(root,'app');
mkdirSync(root,{mode:0o700});
cpSync(new URL('./rotation/app/',import.meta.url),project,{recursive:true});
const {PATH,HOME,USER,TMPDIR,SPINON_SIM_DEVICE_SET}=process.env;
const opts={env:{PATH,HOME,USER,TMPDIR},timeout:30000,stdio:'pipe',encoding:'utf8'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,id,...args],opts);
const flags=['--project',project,'--platform',platform,'--device',id];
const query=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,...flags,'--json'],{encoding:'utf8'})).data;
const save=(file,data)=>writeFileSync(join(root,file+'.json'),JSON.stringify(data,null,2)+'\n');
const test=join(root,'rotation');
if(apple){
  assert.ok(SPINON_SIM_DEVICE_SET);
  assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
  for(const part of ['Tests','project.yml']) {
    cpSync(new URL('./rotation/'+part,import.meta.url),join(test,part),{recursive:true});
  }
  execFileSync('xcodegen',['generate'],{...opts,cwd:test});
}
function xctest(stage){
  const log=join(root,(stage||'build')+'.log');
  try {
    const output=execFileSync('xcodebuild',['-project','Rotation.xcodeproj','-scheme','Rotation',
      '-destination','platform=iOS Simulator,id='+id,'-derivedDataPath',join(root,'derived'),
      '-parallel-testing-enabled','NO','-disableAutomaticPackageResolution','-skipPackageUpdates',
      ...(stage?['test-without-building','-only-testing:Rotation/Rotation/test'+stage]:['build-for-testing'])],
    {...opts,cwd:test,timeout:180000,maxBuffer:8*1024*1024});
    writeFileSync(log,output);
    if(stage) assert.match(output,/Executed 1 test, with 0 failures/);
    if(stage && stage!=='Restore') {
      const row=output.split('\n').find(line=>line.startsWith('SPINON_SCREEN '));
      assert.ok(row,'XCTest 화면 기록 없음');
      return JSON.parse(row.slice('SPINON_SCREEN '.length));
    }
  } catch(error) {
    if(error.stdout) writeFileSync(log,error.stdout);
    throw error;
  }
}
const events=[],steps=[];
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler,'--json'],{stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
createInterface({input:child.stdout}).on('line',line=>{
  const data=JSON.parse(line).data;
  if(data) events.push(data);
});
async function waitFor(label,fn,timeout=20000) {
  const end=Date.now()+timeout;
  do {
    const value=fn();
    if(value) return value;
    if(child.exitCode!==null) break;
    await sleep(200);
  } while(Date.now()<end);
  assert.fail(label+' '+events.slice(-8).map(e=>e.type+'@'+e.generation).join(','));
}
let restore;
try {
  const {app,session}=await waitFor('시작',()=>events.find(e=>e.type==='ready'),1200000);
  assert.equal(events.find(e=>e.type==='built').bundler,bundler);
  let screen;
  if(apple) {
    assert.match(app,/^dev[.]spinon[.]preview[.]p[0-9a-f]{16}$/);
    const swift=join(test,'Tests/Rotation.swift');
    writeFileSync(swift,readFileSync(swift,'utf8').replace('SPINON_TEST_APP',app));
    xctest();
    screen=xctest('Initial');
  }
  const host=apple?{observe:()=>screen,capture:path=>sim('io','screenshot',path)}:mobileInput(platform,app,id);
  await waitFor('첫 제출',()=>events.find(e=>e.type==='document-frame'),60000);
  const tree=()=>query('inspect','tree','--session',session);
  const foreground=()=>host.android('am','start','-n',app+'/dev.spinon.counter.SpinonActivity');
  const rotation=()=>host.android('wm','user-rotation');
  const angle=()=>host.android('settings','get','system','user_rotation');
  const lock=n=>host.android('wm','user-rotation','lock',n);
  if(!apple){
    const mode=rotation(),initial=angle();
    assert.match(mode,/^(free|lock [0-3])$/);
    assert.match(initial,/^[0-3]$/);
    save('original',{mode,initial});
    restore=()=>{
      lock(initial);
      if(mode==='free') host.android('wm','user-rotation','free');
      assert.equal(rotation(),mode);
      assert.equal(angle(),initial);
    };
  }
  async function rotate(wide){
    if(apple){
      if(wide) restore=()=>xctest('Restore');
      screen=xctest(wide?'Landscape':'Portrait');
      if(!wide) restore=null;
    }else lock(wide?'1':'0');
    await sleep(1000);
  }
  async function observe(stage,count,wide) {
    const name=join(root,stage+'.png');
    let rows,scene;
    try {
      await waitFor(stage,()=>{
        rows=host.observe('회전 시험');
        scene=tree();
        const [w,h]=scene.viewport;
        return (wide?w>h:w<h) && rows.some(r=>r.label==='입력 '+[count,count,count].join(' ')) &&
          rows.some(r=>r.label?.startsWith('활성 ')) && rows.some(r=>r.label==='증가') &&
          (!steps.length || scene.revision>steps.at(-1).revision);
      });
    } finally {
      save(stage,{rows,scene:scene&&{...scene,session:undefined,id:undefined}});
      host.capture(name);
    }
    const {source,pid,generation,viewport,scale,revision,frame,document,render,nodes}=scene;
    assert.equal(source,'gpu-submit');
    assert.equal(generation,1);
    const buttons=nodes.filter(n=>n.tag==='button');
    assert.equal(buttons.length,1);
    const [{node,bounds,disabled}]=buttons;
    assert.equal(disabled,false);
    const label=rows.find(x=>x.label?.startsWith('세션 ')).label;
    assert.match(label,/^세션 [a-f0-9]{8}$/);
    const pauses=Number(rows.find(x=>x.label?.startsWith('활성 ')).label.slice(3));
    const button=rows.find(x=>x.label==='증가');
    assert.equal(button.role,apple?'AXButton':'android.widget.Button');
    assert.equal(button.enabled,true);
    const {x,y,width,height}=button.frame;
    const center=[x+width/2,y+height/2].map(Math.round);
    const area=rows.find(x=>x.label?.startsWith('여백 ')).label.slice(3).split(' ').map(Number);
    const [top,right,bottom,left]=area;
    assert.ok(area.length===4&&area.every(x=>Number.isFinite(x)&&x>=0));
    const display=rows[0].frame;
    const unit=apple?scale:1;
    const close=(a,b)=>assert.ok(Math.abs(a-b)<2,a+' / '+b);
    close((viewport[0]+left+right)*scale,display.width*unit);
    close((viewport[1]+top+bottom)*scale,display.height*unit);
    close((x+width/2)*unit,left*scale+bounds[0]+bounds[2]/2);
    close((y+height/2)*unit,top*scale+bounds[1]+bounds[3]/2);
    close(height*unit,bounds[3]);
    close(bounds[3],(wide?56:48)*scale);
    assert.equal(viewport[0]>=600,wide);
    const color=buttons[0].background.map(v=>Math.round(v*255));
    assert.deepEqual(color,wide?[5,122,66,255]:[36,79,202,255]);
    const item={stage,pid,generation,revision,frame,document,render,label,pauses,node,bounds,scale,viewport,center,area,color};
    console.log(stage,JSON.stringify(item));
    assert.ok(Math.abs(bounds[2]-(viewport[0]-48)*scale)<2);
    assert.ok(Math.abs(width*(apple?scale:1)-bounds[2])<2);
    if(steps.length) {
      for(const key of ['pid','generation','label','node']) assert.equal(item[key],steps[0][key]);
      assert.ok(frame>steps.at(-1).frame);
    }
    steps.push(item);
  }
  async function tap(stage,count,wide) {
    if(apple) screen=xctest(stage[0].toUpperCase()+stage.slice(1));
    else host.tap(...steps.at(-1).center.map(String));
    await sleep(550);
    await observe(stage,count,wide);
  }
  await observe('initial',0,false);
  await tap('first',1,false);
  await rotate(true);
  await observe('wide',1,true);
  assert.ok(steps[2].center[0]>steps[0].center[0]);
  await tap('second',2,true);
  if(apple) screen=xctest('Resume');
  else {
    host.android('input','keyevent','3');
    await sleep(1200);
    assert.deepEqual(host.observe('회전 시험'),[]);
    foreground();
  }
  await sleep(900);
  await observe('resumed',2,true);
  assert.ok(steps[4].pauses>steps[3].pauses);
  await tap('third',3,true);
  await rotate(false);
  await observe('portrait',3,false);
  assert.deepEqual(steps[6].viewport,steps[0].viewport);
  await tap('fourth',4,false);
  assert.ok(!events.some(e=>e.type.endsWith('-error') || e.type==='reloaded'));
} finally {
  try {restore?.();}
  finally {
    if(child.exitCode===null && child.signalCode===null) child.kill('SIGINT');
    const [code]=await done;
    save('result',{platform,bundler,steps,events:events.map(({type,generation,code})=>({type,generation,code}))});
    assert.equal(code,0);
  }
}
