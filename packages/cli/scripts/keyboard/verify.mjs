import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const root=resolve(process.argv[2]);
const hints=[null,'NUMERIC','decimal','tel','email','url','search','text','numeric',null];
const types=[1,2,0x2002,3,0x21,0x11,1,1,2,1];
const keyboards=[0,4,8,5,7,3,10,0,4,0];
function check(bundler,platform,probe=false){
  const dir=probe?join(root,'field'):join(root,bundler,platform);
  const read=name=>JSON.parse(readFileSync(join(dir,name+'.json')));
  const build=read('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.device.scale,({web:1,android:2.625,ios:3})[platform]);
  assert.deepEqual(build.files.map(f=>f.name),['app.js','app.js.map',platform==='web'?'index.html':'shell.html']);
  for(const file of build.files){
    assert.match(file.sha256,/^[a-f0-9]{64}$/);
    assert.ok(file.bytes>0);
  }
  for(const name of ['App.jsx','App.css']){
    assert.equal(build.source[name],digest(readFileSync(new URL(name,import.meta.url))));
  }
  for(const [i,attr] of hints.entries()){
    const {input,status,next,png,dom,editor}=read(i);
    const value=i===0?'':i===1?'73':'A73';
    assert.equal(status.label,i+' '+(attr||'default')+' '+(value||'-'));
    assert.equal(input.label,probe?'Code '+keyboards[i]:'Code');
    assert.equal(input.value,value);
    assert.ok(input.enabled&&input.frame.width>0&&input.frame.height>0);
    assert.equal(next.label,'Next');
    assert.equal(next.enabled,i<9);
    const bytes=readFileSync(join(dir,i+'.png'));
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(bytes),png);
    if(platform==='web'){
      assert.equal(input.tag,'input');
      assert.deepEqual(dom,{attr,mode:attr?.toLowerCase()??'',same:true,focused:true});
    }else if(platform==='android'){
      assert.equal(input.role,'android.widget.EditText');
      assert.equal(input.focused,true);
      assert.ok(Number.isSafeInteger(editor.type));
      assert.equal(editor.type&0xffff,types[i]);
      assert.equal(editor.action,attr==='search'?3:6);
      assert.equal(editor.shown,true);
    }else assert.equal(input.role,'AXTextField');
  }
}
for(const b of ['vite','rspack'])for(const p of ['web','android','ios'])check(b,p);
check('vite','ios',true);
console.log('키보드 힌트 · 앱 6개 60단계 · iOS 별도 편집기 검사 10단계');
