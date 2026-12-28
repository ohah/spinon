// 빌드한 시험 앱이 이미 설치된 전용 가상 기기만 사용한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdirSync,readFileSync,realpathSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {adb,simctl} from '../../packages/cli/src/common.mjs';
import {mobileInput} from '../../packages/cli/scripts/record-host.mjs';

const [platform,id,variant,product,out,mode]=process.argv.slice(2);
assert.ok(mode===undefined||mode==='--expanded');
const expanded=mode==='--expanded';
const ios=platform==='ios';
assert.ok(ios||platform==='android');
const titles={views:'NativeCounter',fabric:'FabricCounter',lynx:'LynxCounter',spinon:'스피논'};
assert.ok(Object.hasOwn(titles,variant));
const dir=resolve(product);
const title=titles[variant];
const read=path=>readFileSync(path);
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const hash=path=>digest(read(path));
const pkg=variant==='spinon'?JSON.parse(read(join(dir,'preview.json'))):null;
if(pkg){
  assert.equal(pkg.dev,false);
  assert.match(pkg.id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.equal(pkg.app,ios?'Spinon.app':'Spinon.apk');
}
const app=pkg?pkg.id:'dev.spinon.bench.'+variant;
const output=resolve(out);
mkdirSync(output,{mode:0o700});
const {PATH,HOME,USER,TMPDIR,IDB_SOCKET}=process.env;
const call=(bin,...args)=>execFileSync(bin,args,{encoding:'utf8',env:{PATH,HOME,USER,TMPDIR},
  stdio:'pipe',timeout:30000,maxBuffer:16777216}).trim();
const sim=(cmd,...args)=>call('xcrun',...simctl,cmd,id,...args);
const shell=(...args)=>call(adb,'-s',id,'shell',...args);
const apple=(...args)=>call(process.env.IDB||'idb','--companion',IDB_SOCKET,...args);
assert.match(id,ios?/^[a-f0-9-]{36}$/i:/^emulator-\d+$/);
const host=mobileInput(platform,app,id,IDB_SOCKET);
const data={platform,variant,app,steps:[]};
if(expanded)data.startedAt=new Date().toISOString();
const resource=variant==='fabric'?(ios?'main.jsbundle':'index.android.bundle')
  :variant==='lynx'?'main.lynx.bundle':null;
const save=()=>writeFileSync(join(output,'run.json'),JSON.stringify(data,null,2)+'\n');
const ensureIdle=()=>assert.equal(shell('settings','get','secure','touch_exploration_enabled'),'0');
function confirmProcess(){
  if(ios){
    assert.equal(realpathSync(call('ps','-p',data.pid,'-o','comm=')),
      realpathSync(join(sim('get_app_container',app,'app'),executable)));
  }else{
    assert.equal(shell('pidof',app),data.pid);
    assert.ok(shell('dumpsys','activity','activities').split('\n').some(line=>
      line.includes('mCurrentFocus=Window{')&&line.includes(' '+app+'/')));
  }
}
function inspectAndroid(launch,action){
  ensureIdle();
  const raw=shell('am','instrument','-w','-e','target',app,'-e','launch',launch?'yes':'no',
    ...action?['-e','action',action]:[],'dev.spinon.bench.observer/.Observe');
  assert.match(raw,/INSTRUMENTATION_CODE: 0$/);
  return JSON.parse(raw.match(/^INSTRUMENTATION_RESULT: screen=(.+)$/m)[1]);
}
function inspectIOS(){
  const tree=JSON.parse(apple('ui','describe-all'));
  assert.ok(tree.some(node=>node.role==='AXApplication'&&node.AXLabel===title));
  const nodes=tree.filter(node=>node.role!=='AXApplication'&&node.AXLabel)
    .map(({role,frame,enabled,AXLabel:label})=>({label,role,frame,enabled}));
  return {nodes};
}
const executable=pkg?'Spinon':title;
let screen;
if(ios){
  assert.ok(process.env.SPINON_SIM_DEVICE_SET);
  const path=sim('get_app_container',app,'app');
  data.binary=hash(join(dir,pkg?pkg.app:title+'.app',executable));
  assert.equal(hash(join(path,executable)),data.binary);
  if(resource){
    data.bundle=hash(join(dir,title+'.app',resource));
    assert.equal(hash(join(path,resource)),data.bundle);
  }
  data.scale=host.device.screen_dimensions.density;
  data.pid=call('xcrun',...simctl,'launch','--terminate-running-process',id,app).split(': ').at(-1);
  assert.match(data.pid,/^\d+$/);
  for(let n=0;n<80;n++){
    await sleep(250);
    const tree=JSON.parse(apple('ui','describe-all'));
    if(tree.some(node=>node.role==='AXApplication'&&node.AXLabel===title)
       &&tree.some(node=>node.AXLabel===(expanded?'Next':'Add')))break;
  }
  screen=inspectIOS();
}else{
  assert.equal(shell('getprop','ro.kernel.qemu'),'1');
  const mod=variant==='fabric'?'app':variant;
  const apk=pkg?join(dir,pkg.app):join(dir,mod,'build/outputs/apk/release',mod+'-release.apk');
  data.binary=hash(apk);
  if(resource){
    const asset=execFileSync('unzip',['-p',apk,'assets/'+resource],{maxBuffer:16777216});
    assert.ok(asset.length>0);
    data.bundle=digest(asset);
  }
  const installed=target=>{
    const file=shell('pm','path',target).match(/^package:(\/data\/app\/[A-Za-z0-9~_./=-]+\/base\.apk)$/)?.[1];
    assert.ok(file);
    return shell('sha256sum',file).split(' ')[0];
  };
  assert.equal(installed(app),data.binary);
  data.observer=installed('dev.spinon.bench.observer');
  if(!pkg)assert.equal(data.observer,hash(join(dir,'observer/build/outputs/apk/release/observer-release.apk')));
  data.scale=Number(shell('wm','density').match(/(\d+)$/)[1])/160;
  ensureIdle();
  shell('am','force-stop',app);
  screen=inspectAndroid(true);
  data.pid=shell('pidof',app);
  assert.match(data.pid,/^\d+$/);
}
async function record(input,observation){
  const index=data.steps.length;
  const entry={input,...observation};
  data.steps.push(entry);
  save();
  if(!ios){
    for(let n=0;n<30&&shell('settings','get','secure','touch_exploration_enabled')!=='0';n++)
      await sleep(100);
    ensureIdle();
    assert.equal(observation.exploration,true);
  }
  confirmProcess();
  await sleep(150);
  const png=join(output,index+'.png');
  host.capture(png);
  entry.png=hash(png);
  confirmProcess();
  save();
  console.log(index,entry.nodes.map(n=>n.label).join(' '));
}
await record('start',screen);
if(expanded){
  const {measure}=await import('../expanded/measure.mjs');
  await measure({data,host,ios,record,confirmProcess,ensureIdle,inspectIOS,inspectAndroid});
}else{
  for(const name of ['Remove','Add','Add','Add','Add','Remove','Remove','Remove','Remove']){
    const hits=data.steps.at(-1).nodes.filter(n=>n.label===name&&n.enabled&&
      n.role===(ios?'AXButton':'android.widget.Button'));
    assert.equal(hits.length,1);
    const {x,y,width,height}=hits[0].frame;
    const tap=[Math.round(x+width/2),Math.round(y+height/2)];
    confirmProcess();
    if(!ios)ensureIdle();
    host.tap(...tap.map(String));
    await sleep(550);
    await record({name,tap},ios?inspectIOS():inspectAndroid(false));
  }
  if(!ios){
    for(const action of ['Add','Remove']){
      confirmProcess();
      const before=inspectAndroid(false,action);
      assert.equal(before.applied,true);
      await sleep(500);
      await record({action,before},inspectAndroid(false));
    }
  }
}
if(expanded)data.finishedAt=new Date().toISOString();
data.complete=true;
save();
