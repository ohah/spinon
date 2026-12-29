// 전용 AVD와 Simulator에서 검증 사본이 연 실제 입력란을 관찰한다.
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,renameSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {steps as readOnlySteps,nextPhase} from '../readonly/driver.mjs';
import {steps as selectionSteps} from '../selection/steps.mjs';
import {noticeSteps} from '../selection-events/steps.mjs';
import {editorSteps} from '../editor-input/steps.mjs';
import {inputSteps} from '../input-range/steps.mjs';
import {simctl} from '../../src/common.mjs';

const [buildDir,path,id,socket,mode]=process.argv.slice(2);
const read=file=>readFileSync(join(buildDir,file));
const build=JSON.parse(read('build.json'));
const {platform}=build;
const android=platform==='android';
const pkg=JSON.parse(read('out/preview.json'));
assert.match(pkg.id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
const focused=mode==='selection-focused';
const selection=mode==='selection'||focused;
const locked=mode==='readonly';
const range=mode==='range'||mode==='event'||mode==='notice';
const sequence=mode==='notice'?noticeSteps:mode==='event'?editorSteps(platform):inputSteps;
const direct=((range||locked||mode==='selection')&&android)||mode==='before-direct'||mode==='after-direct';
const plain=mode==='plain';
assert.ok(range||locked||selection||plain||mode==='before'||mode==='after'||(android&&direct));
assert.equal(!!build.hashes.fixture,!plain);
if(android)assert.match(id,/^emulator-\d+$/);
else assert.ok(platform==='ios'&&socket&&process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(path);
mkdirSync(root,{mode:0o700});
const save=(key,data)=>writeFileSync(join(root,key+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const host=mobile(platform,join(buildDir,'out'),pkg,id,socket);
const inside=cmd=>host.android("run-as "+pkg.id+" sh -c '"+cmd+"'");
const wait=async read=>{
  for(let i=0;i<36;i++){
    await sleep(220);
    const value=read();
    if(value)return value;
  }
  throw Error('편집기 갱신 대기 실패');
};
try {
  const device=await host.start();
  save('build',{...build,device});
  if(plain)await checkPlain();
  else await checkMarked();
} finally {await host.close();}

async function checkPlain(){
  for(const [step,value] of [['start',''],['typed','73'],['reset',''],['again','73']]){
    const tree=await wait(()=>{
      const rows=host.observe('Composition',{focus:true});
      return rows.some(r=>r.label==='Code'&&r.value===value)&&rows;
    });
    const file=join(root,step+'.png');
    host.capture(file);
    save(step,{tree,png:digest(readFileSync(file))});
    console.log(step,tree.find(r=>r.label?.startsWith('State '))?.label);
    if(step==='again')break;
    const {x,y,width,height}=tree.find(r=>r.label===(value?'Reset':'Code')).frame;
    const point=[x+width/2,y+height/2].map(n=>String(Math.round(n)));
    if(value)host.tap(...point);
    else await host.type(...point);
    await sleep(620);
  }
}

async function checkMarked(){
  const docs=android?'':join(execFileSync('xcrun',[...simctl,'get_app_container',id,pkg.id,'data'],
    {encoding:'utf8',stdio:'pipe'}).trim(),'Documents');
  const current=()=>{
    const data=android?inside('if test -e files/ime.json; then cat files/ime.json; fi'):
      readFileSync(join(docs,'ime.json'),'utf8');
    return data?JSON.parse(data):null;
  };
  const observe=()=>host.observe(range?'Selection':locked?'Read only':'Composition',{focus:true});
  const tap=row=>{
    const {x,y,width,height}=row.frame;
    host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
  };
  const box=await wait(()=>observe().find(r=>r.label==='Code'));
  if(!direct)tap(box);
  await sleep(810);
  const steps=range?sequence.map(s=>s.step):locked?readOnlySteps:selection?selectionSteps.map(s=>s.step):['start','first','second','finish'];
  if(mode.startsWith('after'))steps.push('again','race','same','done','hint','accept','draft','cancel','fast','hold','old');
  for(const step of steps){
    // Android의 화면 입력기는 시험용 연결의 조합을 끝낼 수 있다. 포커스 검사는
    // 일반 편집까지, 조합 검사는 포커스 없는 별도 연결로 재현한다.
    if(focused&&android&&step==='mark')break;
    if(focused&&step==='expand'&&!current().focus){
      tap(observe().find(r=>r.label==='Code'));
      await wait(()=>current()?.focus);
    }
    if(selection&&step==='tick'){
      tap(observe().find(r=>r.label==='Tick'));
      await wait(()=>observe().some(r=>r.label==='State 0 abcd abcd 1'));
    }
    if(range){
      const button=sequence.find(s=>s.step===step).tap;
      if(button){
        tap(observe().find(r=>r.label===button));
        await sleep(600);
      }
    }
    if(locked&&nextPhase.has(step)){
      tap(observe().find(r=>r.label==='Next'));
      await wait(()=>observe().some(r=>r.label?.startsWith('State '+nextPhase.get(step)+' ')));
    }
    if(step==='old'){
      tap(observe().find(r=>r.label==='Reset'));
      await wait(()=>!current()?.original);
    }
    if(step!=='start'){
      if(android)inside('echo '+step+' >files/ime-tmp && mv files/ime-tmp files/ime-step');
      else{
        writeFileSync(join(docs,'ime-tmp'),step,{flag:'wx'});
        renameSync(join(docs,'ime-tmp'),join(docs,'ime-step'));
      }
    }
    const sample=await wait(()=>{
      const entry=current();
      return entry?.ready&&entry.step===step&&entry;
    });
    await sleep(540);
    const field=current();
    const tree=observe();
    const status=tree.find(r=>r.label?.startsWith('State '));
    console.log(step,field.value,field.start,field.end,field.app,field.type,field.action,
      field.focus,...(range||selection||locked?[field.anchor]:[]),field.caret,field.revision,status?.label);
    const file=join(root,step+'.png');
    host.capture(file);
    save(step,{sample,field,tree,png:digest(readFileSync(file))});
  }
}
