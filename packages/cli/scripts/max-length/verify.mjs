// Chrome의 관찰값과 OS 편집기, 앱의 응답을 따로 비교한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {cases} from './cases.mjs';
import {appFiles} from './app.mjs';
import {instrument,steps} from './driver.mjs';

const [dir,flag]=process.argv.slice(2);
assert.ok(dir&&(!flag||flag==='--current'));
const load=name=>JSON.parse(readFileSync(join(dir,name+'.json')));
const source=name=>readFileSync(new URL('../../../../'+name,import.meta.url),'utf8');
const {product,browserHash,rows}=load('chrome');
assert.match(product,/^Chrome\//);
assert.match(browserHash,/^[0-9a-f]{64}$/);
assert.deepEqual(Object.keys(rows),cases.map(c=>c[0]));
const offsets={middle:5,selected:4,full:2,overflow:3,shorter:3,suffix:3};
const plain=[
  ['one','','7',1],['zero','','',0],['long','AB','AB',0],
  ['lock','','',0],['open','','7',1],['remove','','73',2]
];
for(const platform of ['android','ios']){
  const android=platform==='android';
  const regular=load(platform),driven=load(platform+'-editor');
  assert.equal(regular.hashes.fixture,undefined);
  assert.notEqual(regular.hashes.binary,driven.hashes.binary);
  assert.notEqual(regular.device.app,driven.device.app);
  for(const run of [regular,driven]){
    assert.equal(run.platform,platform);
    assert.equal(run.bundler,android?'vite':'rspack');
    assert.match(run.device.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
    for(const hash of Object.values(run.hashes))assert.match(hash,/^[0-9a-f]{64}$/);
    for(const name of ['packages/renderer/src/document.mjs','crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs',
      'crates/spinon-ffi/src/runtime_gpu/ffi/controls/input.rs']){
      assert.equal(run.hashes[name],regular.hashes[name]);
      if(flag)assert.equal(run.hashes[name],digest(source(name)));
    }
    if(flag){
      for(const [name,data] of Object.entries(appFiles(run===driven))){
        assert.equal(run.hashes[name],digest(data));
      }
    }
    assert.equal(run.hashes.source,regular.hashes.source);
  }
  if(flag){
    const code=source('packages/cli/native/'+(android?'SpinonActivity.java':'ios.mm'));
    assert.equal(digest(code),regular.hashes.source);
    assert.equal(digest(instrument(platform,code)),driven.hashes.fixture);
  }
  assert.equal(regular.frames.length,plain.length);
  for(const [i,[key,before,value,count]] of plain.entries()){
    const {tree,after}=regular.frames[i];
    for(const [list,text,n] of [[tree,before,0],[after,value,count]]){
      assert.ok(list.some(r=>r.label==='State '+i+' '+n+' '+text));
      assert.deepEqual(list.filter(r=>r.label==='Code').map(r=>r.value),[text||key+'-0']);
    }
  }
  assert.equal(driven.frames.length,cases.length);
  for(const [i,row] of cases.entries()){
    const [key,limit,value,start,end,,marks=[]]=row;
    const oracle=rows[key];
    assert.deepEqual(oracle.initial,{value,start,end,input:[]});
    assert.equal(oracle.composing.length,marks.length);
    const {initial,edits}=driven.frames[i];
    assert.deepEqual(edits.map(x=>x.step),steps(row,platform).map(x=>x.step));
    function check(field,expected,count,lo=-1,hi=-1){
      assert.equal(field.original,true,key);
      assert.equal(field.ready,true,key);
      assert.equal(field.status,key+'-'+count,key);
      assert.equal(field.limit,limit??-1,key);
      assert.equal(field.value,expected,key);
      assert.equal(field.app,expected,key);
      assert.ok(field.value.isWellFormed());
      assert.deepEqual([field.start,field.end],[lo,hi],key);
    }
    check(initial,value,0);
    if(android&&key==='overflow')check(edits.shift(),value,0);
    for(const [j,part] of marks.entries()){
      const expected=value.slice(0,start)+part+value.slice(end);
      assert.equal(oracle.composing[j].value,expected,key);
      check(edits[j],expected,j+1,start,start+part.length);
      assert.equal(edits[j].caret,start+part.length,key);
    }
    const field=edits.at(-1);
    const last=oracle.composing.at(-1)?.value??value;
    const {result}=oracle;
    const count=marks.length+Number(last!==result.value);
    check(field,result.value,count);
    assert.equal(field.focus,!android);
    const caret=result.value.length-(value.length-end);
    assert.equal(field.caret,caret,key);
    assert.equal(result.start,offsets[key]??caret,key);
    assert.equal(result.end,result.start,key);
    if(!marks.length)assert.equal(result.input.length,count,key);
  }
  console.log(platform,'일반 입력',plain.length,'편집기',cases.length,'일치');
}
