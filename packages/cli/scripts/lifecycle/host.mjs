import assert from 'node:assert/strict';
import {execFileSync,spawnSync} from 'node:child_process';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {simctl} from '../../src/common.mjs';
import {mobileInput} from '../record-host.mjs';

const {PATH,HOME,USER,TMPDIR}=process.env;
const options={env:{PATH,HOME,USER,TMPDIR},encoding:'utf8',timeout:30000,stdio:'pipe'};
const call=(bin,...args)=>execFileSync(bin,args,options).trim();

export function simulator(root,id,app) {
  const test=join(root,'test');
  mkdirSync(join(test,'Tests'),{recursive:true});
  copyFileSync(new URL('../rotation/project.yml',import.meta.url),join(test,'project.yml'));
  const swift=readFileSync(new URL('./Rotation.swift',import.meta.url),'utf8');
  writeFileSync(join(test,'Tests/Rotation.swift'),swift.replace('SPINON_TEST_APP',app));
  execFileSync('xcodegen',['generate'],{...options,cwd:test});
  let attempt=0;
  function run(name) {
    const result=spawnSync('xcodebuild',['-project','Rotation.xcodeproj','-scheme','Rotation',
      '-destination','platform=iOS Simulator,id='+id,'-derivedDataPath',join(root,'derived'),
      '-parallel-testing-enabled','NO','-disableAutomaticPackageResolution','-skipPackageUpdates',
      ...(name?['test-without-building','-only-testing:Rotation/Rotation/test'+name]:['build-for-testing'])],
    {...options,cwd:test,timeout:180000,maxBuffer:8388608});
    writeFileSync(join(test,++attempt+'.log'),(result.stdout??'')+(result.stderr??''));
    assert.equal(result.status,0,'XCTest '+attempt);
    if(!name) return;
    assert.match(result.stdout,/Executed 1 test, with 0 failures/);
    return result.stdout.split('\n').filter(s=>s.startsWith('SPINON_CYCLE ')).map(s=>JSON.parse(s.slice(13)));
  }
  run();
  function confirm(pid) {
    const path=call('xcrun',...simctl,'get_app_container',id,app,'app');
    assert.ok(call('ps','-p',pid,'-o','comm=').startsWith(path+'/'));
  }
  return {
    capture:path=>call('xcrun',...simctl,'io',id,'screenshot',path),
    read:()=>run('Read')[0],cycle:()=>run('Cycle'),tap:()=>run('Tap')[0],
    memory(pid){
      confirm(pid);
      const rssKiB=Number(call('ps','-p',pid,'-o','rss='));
      const threads=call('ps','-M','-p',pid).split('\n').length-1;
      return {rssKiB,threads};
    },
    leaks(pid,stage){
      confirm(pid);
      const result=spawnSync('xcrun',[...simctl,'spawn',id,'/usr/bin/leaks','-quiet',pid],{...options,timeout:90000,maxBuffer:16777216});
      const output=(result.stdout??'')+(result.stderr??'');
      writeFileSync(join(root,'leaks-'+stage+'.txt'),output,{mode:0o600});
      const match=output.match(/(\d+) leaks? for (\d+) total leaked bytes/);
      return {status:result.status,leaks:match?+match[1]:null,bytes:match?+match[2]:null};
    },
  };
}

export function emulator(root,id,app,submitted) {
  const host=mobileInput('android',app,id);
  const sh=host.android;
  const rotation=()=>sh('wm','user-rotation');
  const angle=()=>sh('settings','get','system','user_rotation');
  const lock=n=>sh('wm','user-rotation','lock',n);
  const mode=rotation(),initial=angle();
  assert.match(mode,/^(free|lock [0-3])$/);
  assert.match(initial,/^[0-3]$/);
  writeFileSync(join(root,'orientation.json'),JSON.stringify({mode,initial})+'\n');
  async function read(phase='portrait') {
    await sleep(550);
    const nodes=host.observe('회전 시험');
    const buttons=nodes.filter(n=>n.role==='android.widget.Button');
    assert.equal(buttons.length,1,phase);
    const [button]=buttons;
    assert.ok(button.enabled&&button.label==='증가');
    const {x,y,width,height}=button.frame;
    const screen=nodes[0].frame;
    return {phase,labels:nodes.map(n=>n.label).filter(s=>s&&s!=='증가'),
      width:screen.width,height:screen.height,button:height,x:x+width/2,y:y+height/2};
  }
  const press=({x,y})=>host.tap(String(Math.round(x)),String(Math.round(y)));
  return {
    capture:host.capture,read,
    start:()=>lock('0'),
    async cycle(){
      lock('1');
      await submitted(true);
      const wide=await read('wide');
      for(let n=0;n<4;n++) press(wide);
      const pressed=await read('pressed');
      await submitted(true,true);
      sh('input','keyevent','3');
      await sleep(1000);
      assert.deepEqual(host.observe('회전 시험'),[]);
      sh('am','start','-W','-n',app+'/dev.spinon.counter.SpinonActivity');
      await submitted(true);
      const active=await read('active');
      lock('0');
      await submitted(false);
      return [wide,pressed,active,await read()];
    },
    async tap(){
      press(await read());
      return read('recovered');
    },
    threadList(pid){
      assert.equal(sh('pidof',app),pid);
      const lines=sh('ps','-T','-p',pid,'-o','PID,TID,COMM').split('\n');
      assert.match(lines.shift(),/^\s*PID\s+TID\s+COMM\s*$/);
      const list=lines.map(line=>{
        const [,owner,tid,name]=line.trim().match(/^(\d+)\s+(\d+)\s+(.+)$/)??[];
        assert.equal(owner,pid);
        return {tid,name};
      });
      assert.equal(sh('pidof',app),pid);
      assert.ok(list.some(t=>t.tid===pid));
      assert.equal(new Set(list.map(t=>t.tid)).size,list.length);
      return list;
    },
    memory(pid){
      assert.equal(sh('pidof',app),pid);
      const memory=sh('dumpsys','meminfo',pid);
      const status=sh('cat','/proc/'+pid+'/status');
      const field=regex=>Number(memory.match(regex)?.[1]);
      return {rssKiB:field(/TOTAL RSS:\s*(\d+)/),pssKiB:field(/TOTAL PSS:\s*(\d+)/),
        nativeKiB:field(/Native Heap\s+(?:\d+\s+){6}(\d+)/),
        threads:Number(status.match(/^Threads:\s*(\d+)/m)?.[1])};
    },
    restore(){
      lock(initial);
      if(mode==='free') sh('wm','user-rotation','free');
      assert.equal(rotation(),mode);
      assert.equal(angle(),initial);
    },
  };
}
