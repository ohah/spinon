// 실제로 받은 원문과 편집기 상태를 비교한다. 조합 중인 문자열과 앱의 응답은 다를 수 있다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {beforeSelection,recordedEditor} from '../burst/recorded-host.mjs';
import {fixture} from '../composition/fixture.mjs';
import {reference,expected} from './expected.mjs';
import {steps} from './steps.mjs';

const recordedCopy=process.argv[3]==='--recorded';
assert.ok(process.argv.length===3||process.argv.length===4&&recordedCopy);
const root=resolve(process.argv[2]);
const local=name=>readFileSync(new URL(name,import.meta.url));
const inputs={'App.jsx':digest(local('App.jsx')),'App.css':digest(local('../keyboard/App.css'))};
const previous={
  android:'2840cbed7d3fc1654410a00e1740e5e011b3607d22377824eaa303bf7d91859a',
  ios:'1b9fe020018faf7c34c8b28a4652609684e2176c22245a573072710cd5a402f0',
};
assert.deepEqual(steps.map(({step})=>step),reference.map(row=>row[0]));
const files=new Map(),devices=new Map(),binaries=new Map();
let checked=0;
function inspect(version,bundler,platform,focused){
  const web=platform==='web',android=platform==='android',before=version==='before';
  const group=version+(focused?'-focus':'');
  const dir=join(root,group,web?bundler:platform);
  const names=[];
  const load=name=>{
    names.push(name);
    return readFileSync(join(dir,name));
  };
  const json=name=>JSON.parse(load(name+'.json'));
  const build=json('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.deepEqual(build.inputs,inputs);
  assert.deepEqual(build.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of build.files){
    assert.match(f.sha256,/^[0-9a-f]{64}$/);
    assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  const key=(web?'web/':'mobile/')+bundler;
  if(!files.has(key))files.set(key,build.files);
  assert.deepEqual(build.files,files.get(key));
  const {app,...device}=build.device;
  if(!devices.has(platform))devices.set(platform,device);
  assert.deepEqual(device,devices.get(platform));
  if(web){
    assert.match(device.version,/HeadlessChrome\/159\./);
    assert.equal(app,undefined);
    assert.equal(build.hashes,undefined);
  }else{
    assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
    assert.equal(device.version,android?'17':'iOS 26.2');
    if(android)assert.equal(device.sdk,'37');
    const {binary,...hashes}=build.hashes;
    const source=local('../../native/'+(android?'SpinonActivity.java':'ios.mm')).toString();
    const now=fixture(platform,source,true).hashes;
    assert.deepEqual(hashes,before?
      {source:beforeSelection[platform],driver:now.driver,fixture:previous[platform]}:recordedEditor(root,platform,now,true,recordedCopy));
    assert.match(binary,/^[0-9a-f]{64}$/);
    const id=version+'/'+platform;
    if(!focused)binaries.set(id,binary);
    assert.equal(binary,binaries.get(id));
    if(!before)assert.notEqual(binary,binaries.get('before/'+platform));
  }
  for(const row of reference){
    const [step]=row;
    if(android&&focused&&step==='mark')break;
    const data=json(step),png=load(step+'.png');
    assert.equal(digest(png),data.png);
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    const [w,h]=device.viewport.map(n=>Math.round(n*device.scale));
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[w,h]);
    const {field,state}=expected(row,platform,before,focused);
    assert.deepEqual(data.field,field,[group,platform,step].join('/'));
    if(web){
      const text=load(step+'.png.txt');
      assert.equal(digest(text),data.snapshot);
      assert.ok(text.includes('StaticText "'+state+'"'));
      assert.ok(text.includes('textbox "Code"'));
    }else{
      const {sample,tree}=data;
      // 종료 콜백의 첫 표본은 마지막 값 적용을 예약한 직후일 수 있다.
      if(step==='finish'&&sample.value==='a한c')
        assert.deepEqual(sample,{...field,value:'a한c',anchor:2,caret:2});
      else assert.deepEqual(sample,field);
      const editors=tree.filter(r=>r.role===(android?'android.widget.EditText':'AXTextField'));
      assert.equal(editors.length,1);
      const [editor]=editors;
      assert.equal(editor.label,'Code');
      assert.equal(editor.value,field.value);
      assert.equal(editor.enabled,true);
      if(android)assert.equal(editor.focused,field.focus);
      assert.deepEqual(tree.map(r=>r.label).filter(s=>s?.startsWith('State ')),[state]);
      assert.equal(tree.filter(r=>r.label==='Tick'&&r.enabled).length,1);
    }
    checked++;
  }
  assert.deepEqual(readdirSync(dir).sort(),names.sort());
}
for(const bundler of ['vite','rspack'])inspect('web',bundler,'web',false);
for(const version of ['before','after','rspack'])for(const platform of ['android','ios']){
  for(const focused of [false,true])inspect(version,version==='rspack'?'rspack':'vite',platform,focused);
}
for(const mode of ['web','mobile']){
  assert.notEqual(files.get(mode+'/vite')[0].sha256,files.get(mode+'/rspack')[0].sha256);
}
assert.equal(checked,181);
console.log('U06 선택 비교 · 웹 28단계, 변경 전 모바일 51단계, 수정 후 102단계');
