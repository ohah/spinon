// 일반 빌드의 한 줄 입력을 OS와 브라우저의 입력 경로로 비교한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';

const [path,dest,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(path&&dest&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
const root=resolve(path),app=join(root,'app'),out=join(root,'out'),record=resolve(dest);
for(const dir of [root,app,record])mkdirSync(dir,{mode:0o700});
const source=name=>digest(readFileSync(new URL('../../../../'+name,import.meta.url)));
const inputs={};
if(platform!=='web'){
  inputs.host=source('packages/cli/native/'+(platform==='android'?'SpinonActivity.java':'ios.mm'));
  inputs.renderer=source('packages/renderer/src/document.mjs');
  inputs.controls=source('crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs');
  inputs.dispatch=source('crates/spinon-runtime/src/host/document.rs');
}
for(const name of ['App.jsx','App.css','spinon.json']){
  const bytes=name==='spinon.json'?Buffer.from(JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'})):
    readFileSync(new URL(name==='App.css'?'../keyboard/App.css':name,import.meta.url));
  writeFileSync(join(app,name),bytes);
  inputs[name]=digest(bytes);
}
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const args=['build','--project',app,'--platform',platform,'--bundler',bundler,'--out',out,'--json'];
const {data}=JSON.parse(execFileSync(process.execPath,[cli,...args],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
const load=name=>readFileSync(join(out,name));
for(const file of data.files){
  const bytes=load(file.name);
  assert.equal(digest(bytes),file.sha256);
  assert.equal(bytes.length,file.bytes);
}
const web=platform==='web',android=platform==='android';
if(!web){
  const code=android?execFileSync('unzip',['-p',join(out,'Spinon.apk'),'classes*.dex'],{maxBuffer:32*1024*1024}):
    load('Spinon.app/Spinon');
  for(const word of ['ime-step','checkComposition'])assert.ok(!code.includes(word));
  inputs.binary=digest(code);
}
const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
const point=({x,y,width,height})=>[x+width/2,y+height/2].map(n=>String(Math.round(n)));
const read=()=>host.evaluate(`(()=>{
  const e=document.querySelector('input');
  if(!window.first)window.first=e;
  return {value:e.value,enabled:!e.disabled,locked:e.readOnly,attr:e.getAttribute('readonly'),
    anchor:e.selectionStart,caret:e.selectionEnd,focused:e===document.activeElement,
    same:e===window.first,status:document.querySelectorAll('p')[1].textContent};
})()`);
const observe=async phase=>{
  for(let i=0;i<25;i++){
    await sleep(180);
    const rows=host.observe('Read only',{focus:true});
    if(rows.some(r=>r.label?.startsWith('State '+phase+' ')))return rows;
  }
  throw Error('화면 갱신 대기 실패 '+phase);
};
const frames=[];
try{
  const device=await host.start();
  for(let phase=0;phase<6;phase++){
    const before=await observe(phase);
    const step={phase,before};
    if(web){
      host.evaluate(`(()=>{const e=document.querySelector('input');e.focus();
        if(${phase}===0)e.setSelectionRange(1,3);else e.setSelectionRange(e.value.length,e.value.length);
        return true})()`);
      step.selection=read();
      if(phase!==4){host.insert('7');host.insert('3');}
    }else if(phase!==4){
      const row=before.find(r=>r.label==='Code');
      await host.type(...point(row.frame));
    }
    await sleep(600);
    step.after=await observe(phase);
    if(web)step.field=read();
    const file=join(record,phase+'.png');
    host.capture(file);
    step.png=digest(readFileSync(file));
    if(web)step.snapshot=digest(readFileSync(file+'.txt'));
    frames.push(step);
    console.log(phase,step.after.find(r=>r.label?.startsWith('State ')).label,
      web?step.field:step.after.find(r=>r.label==='Code'));
    if(phase<5){
      if(web)host.evaluate("document.querySelector('button').click(),true");
      else host.tap(...point(step.after.find(r=>r.label==='Next').frame));
    }
  }
  writeFileSync(join(record,'result.json'),JSON.stringify({platform,bundler,device,inputs,files:data.files,frames},null,2)+'\n',{flag:'wx'});
}finally{await host.close();}
