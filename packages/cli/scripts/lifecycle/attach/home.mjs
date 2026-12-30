// 별도 검사 APK를 제거한 뒤 처음 빌드한 서명으로 Home 복귀와 좌표 입력을 대조한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {mobileInput} from '../../record-host.mjs';
import {adb} from '../../../src/common.mjs';
import {digest} from '../../../src/graph-files.mjs';

const [folder,serial]=process.argv.slice(2);
assert.equal(process.argv.length,4);
assert.match(serial,/^emulator-[0-9]+$/);
const root=resolve(folder),dir=join(root,'out'),dest=join(root,'home');
const {id,app,dev}=JSON.parse(readFileSync(join(dir,'preview.json')));
assert.match(id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
assert.equal(app,'Spinon.apk');
assert.equal(dev,false);
const input=mobileInput('android',id,serial);
const sh=input.android;
const device=(...args)=>execFileSync(adb,['-s',serial,...args],{encoding:'utf8',timeout:60000});
assert.equal(sh('getprop','ro.kernel.qemu'),'1');
assert.equal(sh('pm','list','packages',id),'');
const bin=join(dir,app);
const payload=name=>digest(execFileSync('unzip',['-p',bin,name],{maxBuffer:128*1024*1024}));
const appHashes={dex:payload('classes.dex'),native:payload('lib/arm64-v8a/libcounter.so'),
  manifest:payload('AndroidManifest.xml')};
assert.deepEqual(appHashes,JSON.parse(readFileSync(join(root,'run.json'))).app);
mkdirSync(dest);
const source=file=>digest(readFileSync(new URL(file,import.meta.url)));
const report={app:appHashes,driver:source('home.mjs'),ui:source('../../record-host.mjs'),steps:[]};
const launch=()=>sh('am','start','-W','-n',id+'/dev.spinon.counter.SpinonActivity');
const pid=()=>sh('pidof',id);
const visible=()=>sh('dumpsys','window').split('\n').some(s=>s.includes('mCurrentFocus=')&&s.includes(id+'/'));
assert.match(device('install',bin),/Success/);
try{
  launch();
  const processId=pid();
  assert.match(processId,/^[1-9][0-9]*$/);
  for(const [index,name] of ['start','pressed','home','returned','fresh'].entries()){
    let point=null;
    if(index===1||index===4){
      const {x,y,width,height}=report.steps.at(-1).button.frame;
      point=[Math.round(x+width/2),Math.round(y+height/2)];
      assert.ok(visible());
      sh('input','tap',...point.map(String));
    }
    if(index===2)sh('input','keyevent','KEYCODE_HOME');
    if(index===3)launch();
    await sleep(800);
    assert.equal(pid(),processId);
    const focused=visible();
    assert.equal(focused,index!==2);
    const rows=input.observe();
    const state={name,point,focused,processId};
    if(focused){
      const buttons=rows.filter(r=>r.role==='android.widget.Button');
      assert.equal(buttons.length,1);
      state.button=buttons[0];
      assert.equal(state.button.label,[0,1,null,1,2][index]+' -');
      assert.ok(visible());
      const file=join(dest,name+'.png');
      input.capture(file);
      state.png=digest(readFileSync(file));
    }else assert.equal(rows.length,0);
    report.steps.push(state);
    writeFileSync(join(dest,'home.json'),JSON.stringify(report,null,2)+'\n');
    console.log(name,state.button?.label??'앱 창 없음');
  }
}finally{
  assert.match(device('uninstall',id),/Success/);
}
