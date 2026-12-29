import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';

const args=process.argv.slice(2);
const fieldOnly=args[0]==='--field';
const enter=fieldOnly||args[0]==='--enter';
if(enter)args.shift();
assert.equal(args.length,1);
const root=resolve(args[0]);
const enterHints=[null,'DONE','go','next','previous','enter','send',null,'search',null];
const actions=[3,6,2,5,7,1,4,3,3,6];
const returns=[0,9,1,4,0,0,7,0,6,0];
const hints=enter?[...Array(8).fill('search'),'email',null]:[null,'NUMERIC','decimal','tel','email','url','search','text','numeric',null];
const types=enter?[...Array(8).fill(1),0x21,1]:[1,2,0x2002,3,0x21,0x11,1,1,2,1];
// 검색용 키보드에서 요청한 키를 무시하던 이전 호스트의 필드 기록은 이 경로에서만 재생한다.
const original=resolve(fileURLToPath(new URL('../../../../spec/internal/evidence/u06-enter-key-2026-12-29',import.meta.url)));
const search=(!fieldOnly&&root===original)?[...Array(8).fill(10),7,0]:[10,0,10,0,0,0,0,10,7,0];
const keyboards=enter?search:[0,4,8,5,7,3,10,0,4,0];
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
    assert.equal(build.source[name],digest(readFileSync(new URL(enter&&name==='App.jsx'?'Enter.jsx':name,import.meta.url))));
  }
  for(const [i,attr] of hints.entries()){
    const {input,status,next,png,dom,editor}=read(i);
    const value=i===0?'':i===1?'73':'A73';
    const hint=enterHints[i];
    assert.equal(status.label,i+' '+((enter?hint:attr)||'default')+' '+(value||'-'));
    const label=enter?'Code '+keyboards[i]+' '+returns[i]:'Code '+keyboards[i];
    assert.equal(input.label,probe?label:'Code');
    assert.equal(input.value,value);
    assert.ok(input.enabled&&input.frame.width>0&&input.frame.height>0);
    assert.equal(next.label,'Next');
    assert.equal(next.enabled,i<9);
    const bytes=readFileSync(join(dir,i+'.png'));
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(digest(bytes),png);
    if(platform==='web'){
      assert.equal(input.tag,'input');
      const expected={attr,mode:attr?.toLowerCase()??'',same:true,focused:true};
      if(enter)expected.enter={hint:hint?.toLowerCase()??'',attr:hint};
      assert.deepEqual(dom,expected);
    }else if(platform==='android'){
      assert.equal(input.role,'android.widget.EditText');
      assert.equal(input.focused,true);
      assert.ok(Number.isSafeInteger(editor.type));
      assert.equal(editor.type&0xffff,types[i]);
      assert.equal(editor.action,enter?actions[i]:attr==='search'?3:6);
      assert.equal(editor.shown,true);
    }else assert.equal(input.role,'AXTextField');
  }
}
if(!fieldOnly)for(const b of ['vite','rspack'])for(const p of ['web','android','ios'])check(b,p);
check('vite','ios',true);
if(fieldOnly)console.log('iOS 편집기 속성 10단계');
else console.log(enter?'Enter 키 표시':'키보드 힌트','· 앱 6개 60단계 · iOS 별도 편집기 검사 10단계');
