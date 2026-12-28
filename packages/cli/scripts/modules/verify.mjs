import assert from 'node:assert/strict';
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {projectInfo} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';
import {generateModuleBindings,verifyModuleBindings} from '../../src/module-contract.mjs';

const root=resolve(process.argv[2]);
const app=mkdtempSync(join(tmpdir(),'spinon-registered-'));
const inputs={};
let bindings;
try{
  for(const name of ['App.jsx','types.mts','spinon.json','App.css','notes.cpp']){
    const file=['App.css','notes.cpp'].includes(name)?'../../examples/native/'+name:name;
    const target=join(app,name);
    copyFileSync(new URL(file,import.meta.url),target);
    inputs[name]=digest(readFileSync(target));
  }
  const out=join(app,'generated');
  const info=projectInfo(app);
  bindings=generateModuleBindings(out,info);
  verifyModuleBindings(out,info);
  assert.equal(bindings.api,'0.1.0');
  assert.deepEqual(bindings.modules,['storage','network','state','camera','extension']);
  for(const name of bindings.files)inputs['generated/'+name]=digest(readFileSync(join(out,name)));
}finally{rmSync(app,{recursive:true,force:true});}

for(const b of ['vite','rspack'])for(const p of ['web','android','ios']){
  const path=join(root,b,p);
  const read=name=>JSON.parse(readFileSync(join(path,name+'.json')));
  const build=read('build');
  assert.equal(build.platform,p);
  assert.equal(build.bundler,b);
  assert.equal(build.device.scale,({web:1,android:2.625,ios:3})[p]);
  assert.deepEqual(build.bindings,bindings);
  assert.deepEqual(build.inputs,inputs);
  assert.deepEqual(build.files.map(f=>f.name),['app.js','app.js.map',p==='web'?'index.html':'shell.html']);
  for(const file of build.files){
    assert.ok(file.bytes>0);
    assert.match(file.sha256,/^[a-f0-9]{64}$/);
  }
  for(const [i,label] of ['대기',p+' 73',p+' 74'].entries()){
    const {rows,png}=read(i);
    const data=readFileSync(join(path,i+'.png'));
    assert.equal(data.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(data),png);
    const role=({web:'button',android:'android.widget.Button',ios:'AXButton'})[p];
    const buttons=rows.filter(row=>(row.tag||row.role)===role);
    assert.equal(buttons.length,1);
    assert.ok(buttons[0].enabled&&buttons[0].label==='확인');
    for(const expected of ['모듈 비교',label])assert.equal(rows.filter(r=>r.label===expected).length,1);
  }
}
console.log('모듈 등록 5종 · 프로덕션 앱 6개 · 입력 전후 18단계');
