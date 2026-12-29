// React DOM에서 실제 선택과 편집 응답을 수집한다. 한글은 조합을 마친 글자를 넣는다.
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {steps} from './steps.mjs';

const [path,dest,bundler]=process.argv.slice(2);
assert.ok(path&&dest&&['vite','rspack'].includes(bundler));
const root=resolve(path),app=join(root,'app'),out=join(root,'out'),record=resolve(dest);
mkdirSync(root,{mode:0o700});
mkdirSync(app);
mkdirSync(record,{mode:0o700});
const save=(key,data)=>writeFileSync(join(record,key+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
const inputs={};
for(const name of ['App.jsx','App.css']){
  const bytes=readFileSync(new URL(name==='App.css'?'../keyboard/App.css':name,import.meta.url));
  writeFileSync(join(app,name),bytes);
  inputs[name]=digest(bytes);
}
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform','web',
  '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
const load=name=>readFileSync(join(out,name));
for(const file of data.files){
  const bytes=load(file.name);
  assert.equal(digest(bytes),file.sha256);
  assert.equal(file.bytes,bytes.length);
}
const host=await browser(load);
try{
  const device=await host.start();
  save('build',{platform:'web',device,bundler,files:data.files,inputs});
  for(const {step,range,insert} of steps){
    if(range)host.evaluate(`(()=>{const e=document.querySelector('input');e.focus();
      e.setSelectionRange(${range[0]},${range[1]<0?'e.value.length':range[1]});return true;})()`);
    if(step==='tick')host.evaluate("document.querySelector('button').click(),true");
    if(insert)host.insert(insert);
    await sleep(100);
    const field=host.evaluate(`(()=>{const e=document.querySelector('input');return {
      value:e.value,anchor:e.selectionStart,caret:e.selectionEnd,focus:document.activeElement===e,
      state:document.querySelectorAll('p')[1].textContent};})()`);
    console.log(step,field.anchor,field.caret,field.state);
    const file=join(record,step+'.png');
    host.capture(file);
    save(step,{field,png:digest(readFileSync(file)),snapshot:digest(readFileSync(file+'.txt'))});
  }
}finally{host.close();}
