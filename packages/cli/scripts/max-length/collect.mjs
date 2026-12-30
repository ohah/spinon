import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,renameSync,existsSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {simctl} from '../../src/common.mjs';
import {mobile} from '../record-host.mjs';
import {cases} from './cases.mjs';
import {steps} from './driver.mjs';

const [dir,dest,id,socket]=process.argv.slice(2);
const build=JSON.parse(readFileSync(join(dir,'build.json')));
const {platform,hashes}=build;
const android=platform==='android';
if(android)assert.match(id,/^emulator-\d+$/);
else assert.ok(platform==='ios'&&socket&&process.env.SPINON_SIM_DEVICE_SET);
const out=join(dir,'out'),pkg=JSON.parse(readFileSync(join(out,'preview.json')));
assert.match(pkg.id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
const host=mobile(platform,out,pkg,id,socket);
const inside=cmd=>host.android("run-as "+pkg.id+" sh -c '"+cmd+"'");
async function wait(read,name){
  for(let i=0;i<32;i++){
    await sleep(180);
    const value=read();
    if(value)return value;
  }
  throw Error('화면 대기 실패 '+name);
}
const point=({x,y,width,height})=>[x+width/2,y+height/2].map(n=>String(Math.round(n)));
const frames=[];
try{
  const device=await host.start();
  const docs=android?'':join(execFileSync('xcrun',[...simctl,'get_app_container',id,pkg.id,'data'],
    {encoding:'utf8',stdio:'pipe'}).trim(),'Documents');
  const current=()=>{
    const file=join(docs,'ime.json');
    const raw=android?inside('if test -e files/ime.json; then cat files/ime.json; fi'):
      existsSync(file)&&readFileSync(file,'utf8');
    return raw&&JSON.parse(raw);
  };
  const state=i=>wait(()=>{
    const tree=host.observe('Length',{focus:true});
    return tree.some(r=>r.label?.startsWith('State '+i+' '))&&tree;
  },i);
  const count=hashes.fixture?cases.length:6;
  let next;
  for(let i=0;i<count;i++){
    if(i)host.tap(...next);
    if(!i||!hashes.fixture){
      const tree=await state(i);
      next=point(tree.find(r=>r.label==='Next').frame);
      if(!hashes.fixture){
        await host.type(...point(tree.find(r=>r.label==='Code').frame));
        await sleep(600);
        const after=await state(i);
        console.log(i,after.find(r=>r.label?.startsWith('State ')).label,after.find(r=>r.label==='Code').value);
        frames.push({tree,after});
        continue;
      }
    }
    const key=cases[i][0];
    const initial=await wait(()=>{
      const field=current();
      return field?.ready&&field.status===key+'-0'&&field;
    },key);
    const edits=[];
    for(const {step} of steps(cases[i],platform)){
      assert.match(step,/^[a-z0-9-]+$/);
      if(android)inside('echo '+step+' >files/ime-tmp && mv files/ime-tmp files/ime-step');
      else{
        writeFileSync(join(docs,'ime-tmp'),step,{flag:'wx'});
        renameSync(join(docs,'ime-tmp'),join(docs,'ime-step'));
      }
      await wait(()=>current()?.step===step,step);
      await sleep(480);
      const field=await wait(()=>{
        const entry=current();
        return entry?.ready&&entry.step===step&&entry;
      },step);
      edits.push(field);
      console.log(field.status,field.value,field.app,field.start,field.end,field.caret,field.limit);
    }
    frames.push({initial,edits});
  }
  writeFileSync(dest,JSON.stringify({...build,device,frames},null,2)+'\n',{flag:'wx'});
}finally{await host.close();}
