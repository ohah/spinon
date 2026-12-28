import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';

const [base,platform,id,socket,folder]=process.argv.slice(2);
const ios=platform==='ios';
assert.ok(ios||platform==='android');
assert.match(id,ios?/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i:/^emulator-\d+$/);
assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
const dir=resolve(base,platform);
const out=resolve(folder);
mkdirSync(out,{mode:0o700});
const load=name=>readFileSync(join(dir,name));
const pkg=JSON.parse(load('preview.json'));
const {data}=JSON.parse(readFileSync(dir+'.json'));
for(const file of data.files)assert.equal(digest(load(file.name)),file.sha256);
const host=mobile(platform,dir,pkg,id,socket);
const apple=(...args)=>execFileSync(process.env.IDB||'idb',['--companion',socket,'ui',...args],
  {stdio:'pipe',timeout:15000,env:(({PATH,HOME,USER,TMPDIR})=>({PATH,HOME,USER,TMPDIR}))(process.env)});
const save=(name,value)=>writeFileSync(join(out,name+'.json'),JSON.stringify(value,null,2)+'\n');
const steps=[];
const device=host.start();
try{
  save('build',{platform,device,bundler:data.bundler,files:data.files,
    binary:digest(load(ios?'Spinon.app/Spinon':'Spinon.apk'))});
  const observe=async (action,initial=false)=>{
    let rows;
    for(let i=0;i<15;i++){
      await sleep(i?250:550);
      rows=host.observe('터치 확인');
      if(rows.some(row=>row.label==='터치 확인')||!initial)break;
    }
    const buttons=rows.filter(r=>r.role?.endsWith('Button'));
    const labels=rows.map(r=>r.label);
    const step={action,button:buttons[0]?.label,frame:buttons[0]?.frame,
      label:labels.find(l=>l?.startsWith('호출 ')),target:labels.find(l=>l?.startsWith('대상 '))};
    steps.push(step);
    save('steps',steps);
    console.log(platform,action,step.button,step.label,step.target);
    assert.equal(buttons.length,1);
    assert.ok(labels.includes('터치 확인')&&step.label&&step.target);
    host.capture(join(out,action+'.png'));
    return step;
  };
  const {frame}=await observe('start',true);
  const x=String(Math.round(frame.x+frame.width/2)),y=String(Math.round(frame.y+frame.height/2));
  const up=String(Math.round(frame.y-frame.height/2));
  const hold=()=>ios?apple('tap','--duration','0.18',x,y):host.android('input','swipe',x,y,x,y,'180');
  if(ios)apple('swipe','--duration','0.25',x,y,x,up);
  else host.android('input','swipe',x,y,x,up,'250');
  await observe('pan');
  host.tap(x,y);
  await sleep(650);
  hold();
  await sleep(4900);
  await observe('replace');
  hold();
  await observe('fresh');
  host.tap(x,y);
  await observe('removed');
  for(const s of steps)assert.deepEqual(s.frame,frame);
  assert.deepEqual(steps.map(s=>[s.label,s.target,s.button]),[
    ['호출 0 0 0','대상 0','처음'],['호출 0 0 0','대상 0','처음'],
    ['호출 1 0 0','대상 81','최종'],['호출 1 0 1','대상 81','최종'],['호출 1 0 1','대상 81','최종']]);
} finally {host.close();}
