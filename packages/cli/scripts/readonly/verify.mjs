// 앱이 표시한 값과 OS의 편집기·브라우저 DOM을 따로 확인한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';
import {steps} from './driver.mjs';
import {beforeRange,readOnlyInputs,readOnlyEditor} from '../burst/recorded-host.mjs';

const recordedCopy=process.argv[3]==='--recorded-readonly';
assert.ok(process.argv.length===3||process.argv.length===4&&recordedCopy);
const root=resolve(process.argv[2]);
const reference=recordedCopy?beforeRange:root;
const local=name=>readFileSync(new URL(name,import.meta.url));
const hash=name=>digest(local(name));
const inputs={'App.jsx':hash('App.jsx'),'App.css':hash('../keyboard/App.css'),
  'spinon.json':digest(JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}))};
const before=['A💙한','B','B','B73','B73','B73'], after=['A💙한','B','B73','B73','B73','B7373'];
const devices=new Map(),bundles=new Map(),executables=new Set();
const payload=JSON.parse(readFileSync(join(root,'payload.json')));
assert.deepEqual(Object.keys(payload).sort(),['android-rspack','android-vite','editor-android','editor-ios','ios-rspack','ios-vite']);
function checkBundle({platform,bundler,device,files},p,b,binary,driven=false){
  assert.deepEqual([platform,bundler],[p,b]);
  const {app,...meta}=device;
  const web=p==='web';
  if(web){
    assert.equal(app,undefined);
    assert.match(meta.version,/HeadlessChrome\/159\./);
  }else{
    assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
    assert.equal(meta.version,p==='android'?'17':'iOS 26.2');
    if(p==='android')assert.equal(meta.sdk,'37');
    assert.match(binary,/^[a-f0-9]{64}$/);
    const item=payload[driven?'editor-'+p:p+'-'+b];
    assert.match(item.host,/^[a-f0-9]{64}$/);
    assert.deepEqual(item,{binary,host:p==='ios'?binary:item.host,'app.js':files[0].sha256,'shell.html':files[2].sha256});
    executables.add(binary+'/'+item.host);
  }
  if(!devices.has(p))devices.set(p,meta);
  assert.deepEqual(meta,devices.get(p));
  assert.deepEqual(files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of files){
    assert.match(f.sha256,/^[0-9a-f]{64}$/);
    assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  const key=(web?'web':'mobile')+b;
  if(!bundles.has(key))bundles.set(key,files);
  assert.deepEqual(files,bundles.get(key));
}

function screen(tree,p,value,enabled,status){
  const code=tree.filter(r=>r.label==='Code');
  assert.equal(code.length,1);
  const [editor]=code;
  assert.equal(p==='web'?editor.tag:editor.role,
    {android:'android.widget.EditText',ios:'AXTextField',web:'input'}[p]);
  assert.deepEqual([editor.value,editor.enabled],[value,enabled]);
  const frame=editor.frame||editor;
  assert.ok(frame.width>0&&frame.height>0);
  assert.deepEqual(tree.map(t=>t.label).filter(s=>s?.startsWith('State ')),[status]);
  assert.equal(tree.filter(r=>r.label==='Next'&&r.enabled).length,1);
  return editor;
}
function ordinary(step,p,i){
  assert.equal(step.phase,i);
  const enabled=i!==4,locked=i!==2&&i!==5;
  for(const first of [true,false]){
    const value=(first?before:after)[i];
    const count=(first?[0,0,0,2,2,2]:[0,0,2,2,2,4])[i];
    const status='State '+i+' '+count+' '+value;
    const editor=screen(first?step.before:step.after,p,value,enabled,status);
    if(p==='web'){
      assert.deepEqual(first?step.selection:step.field,{
        anchor:i===0?1:value.length,caret:i===0?3:value.length,attr:locked?'':null,
        enabled,focused:enabled,locked,same:true,status,value});
    }else if(p==='android'&&!first)assert.equal(editor.focused,enabled);
  }
}

function png(data,sha){
  assert.equal(data.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.equal(digest(data),sha);
}
const main=p=>'../../native/'+(p==='ios'?'ios.mm':'SpinonActivity.java');
for(const p of ['web','android','ios'])for(const b of ['vite','rspack']){
  const folder=join(root,p+'-'+b),seen=[];
  const read=name=>{seen.push(name);return readFileSync(join(folder,name));};
  const run=JSON.parse(read('result.json'));
  checkBundle(run,p,b,run.inputs.binary);
  const expected={...inputs};
  if(p!=='web')Object.assign(expected,readOnlyInputs(reference,p,{
    host:hash(main(p)),binary:run.inputs.binary,
    controls:hash('../../../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs'),
    dispatch:hash('../../../../crates/spinon-runtime/src/host/document.rs'),
    renderer:hash('../../../renderer/src/document.mjs'),
  }));
  assert.deepEqual(run.inputs,expected);
  assert.equal(run.frames.length,6);
  for(const [i,step] of run.frames.entries()){
    ordinary(step,p,i);
    png(read(i+'.png'),step.png);
    if(p==='web'){
      const snapshot=read(i+'.png.txt');
      assert.equal(digest(snapshot),step.snapshot);
      assert.ok(snapshot.includes('textbox "Code"'));
      assert.ok(snapshot.includes('StaticText "'+step.field.status+'"'));
    }
  }
  for(const [i,mutate] of [
    [0,r=>r.after.find(x=>x.label==='Code').enabled=false],
    [2,r=>r.after.find(x=>x.label==='Code').value='B'],
    [3,r=>r.after.find(x=>x.label.startsWith('State ')).label='State 3 3 B73'],
    [4,r=>r.before.find(x=>x.label==='Code').enabled=true],
    [5,r=>r.after.find(x=>x.label==='Code').value='B73'],
  ]){
    const changed=structuredClone(run.frames[i]);
    mutate(changed);
    assert.throws(()=>ordinary(changed,p,i),assert.AssertionError);
  }
  assert.deepEqual(readdirSync(folder).sort(),seen.sort());
  console.log(p,b,'일반 앱 6단계와 잘못된 기록 5건 구별');
}
for(const mode of ['web','mobile']){
  assert.notEqual(bundles.get(mode+'vite')[0].sha256,bundles.get(mode+'rspack')[0].sha256);
}

function driven(row,p,i){
  const step=steps[i],android=p==='android',locked=i<3||i>=5&&i<8;
  const phase=[0,0,1,2,2,3,3,4,5,5][i];
  const value=['A💙한','A💙한','B','B','B한','B한','B한','B한','B한','B한!'][i];
  const editor=screen(row.tree,p,value,phase!==4,'State '+phase+' '+(i<4?0:i===9?2:1)+' '+value);
  const expected={
    step,original:true,value,app:value,start:step==='mark'?1:-1,end:step==='mark'?2:-1,
    anchor:i<2?1:value.length,caret:i<2?3:value.length,ready:true,
    focus:!android&&(i<2||step==='mark'||step==='fresh'),revision:[1,1,2,3,4,5,5,6,7,8][i],
    action:0,type:android&&!locked?1:0,
    ...(android?{editable:!locked,selectable:locked}:{copy:i<2,cut:false}),
  };
  if(android)assert.equal(editor.focused,expected.focus);
  assert.deepEqual(row.field,expected,p+'/'+step);
  assert.deepEqual(row.sample,expected,p+'/'+step+'/first');
}
assert.deepEqual(steps,['range','attempt','value','open','mark','lock','late','off','remove','fresh']);
for(const p of ['android','ios']){
  const folder=join(root,'editor-'+p),seen=[];
  const read=name=>{seen.push(name);return readFileSync(join(folder,name));};
  const build=JSON.parse(read('build.json'));
  const {binary,...hashes}=build.hashes;
  checkBundle(build,p,'vite',binary,true);
  assert.deepEqual(build.inputs,{'App.jsx':inputs['App.jsx'],'App.css':inputs['App.css']});
  assert.deepEqual(hashes,readOnlyEditor(reference,p,fixture(p,local(main(p)).toString(),'readonly').hashes,false));
  assert.notEqual(binary,JSON.parse(readFileSync(join(root,p+'-vite','result.json'))).inputs.binary);
  for(const [i,step] of steps.entries()){
    const row=JSON.parse(read(step+'.json'));
    png(read(step+'.png'),row.png);
    driven(row,p,i);
    for(const key of ['ready','original','value','app','anchor','caret','revision','start','end']){
      const bad=structuredClone(row);
      delete bad.field[key];
      assert.throws(()=>driven(bad,p,i),assert.AssertionError);
    }
  }
  assert.deepEqual(readdirSync(folder).sort(),seen.sort());
  console.log(p,'편집기 10단계와 필드 누락 90건 구별');
}
const vite=payload['android-vite'],rspack=payload['android-rspack'];
assert.equal(vite.binary,rspack.binary);
assert.notEqual(vite.host,rspack.host);
assert.equal(vite.host,payload['editor-android'].host);
assert.equal(executables.size,6);
console.log('Android DEX와 공유 라이브러리, iOS 실행 파일의 조합 6개 확인');
