// 문서 전파와 실제로 교체한 문자, 조합 범위, 실행 파일과 화면을 독립적으로 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,relative,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';
import {sources} from './source.mjs';
import {editorSteps} from './steps.mjs';

assert.equal(process.argv.length,3);
const root=resolve(process.argv[2]);
const local=path=>readFileSync(new URL(path,import.meta.url));
const files=new Set(),devices=new Map(),apps=new Set(),bundles=new Map(),programs=new Set();
function read(name){
  files.add(name);
  return readFileSync(join(root,name));
}
const json=path=>JSON.parse(read(path+'.json'));
const sha=/^[0-9a-f]{64}$/;
const payload=json('payload');
let screens=0;
function build(key,framework,bundler,platform){
  const entry=json(key+'/build'),{app,...device}=entry.device;
  const web=platform==='web',android=platform==='android',editor=key.includes('editor-');
  assert.deepEqual([entry.platform,entry.bundler],[platform,bundler]);
  assert.match(device.version,web?/HeadlessChrome\/159\./:android?/^17$/:/^iOS 26\.2$/);
  if(!devices.has(platform))devices.set(platform,device);
  assert.deepEqual(device,devices.get(platform));
  if(!editor){
    assert.equal(entry.framework,framework);
    assert.deepEqual(entry.inputs,sources(framework).hashes);
  }
  assert.deepEqual(entry.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of entry.files){
    assert.match(f.sha256,sha);
    assert.ok(f.bytes>0&&Number.isSafeInteger(f.bytes));
  }
  const group=editor?'editor':(key.startsWith('before-')?'before':web?'web-':'app-')+framework+'-'+bundler;
  if(!bundles.has(group))bundles.set(group,entry.files);
  assert.deepEqual(entry.files,bundles.get(group));
  if(web){
    assert.equal(app,undefined);
    assert.equal(entry.binary,undefined);
    return;
  }
  assert.match(app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
  assert.ok(!apps.has(app));
  apps.add(app);
  const pkg=payload[app];
  assert.ok(pkg);
  assert.deepEqual([pkg.platform,pkg.files,pkg.fixture,pkg.diagnostic],
    [platform,entry.files,editor,key.startsWith('diagnostic-')]);
  for(const hash of [pkg.binary,pkg.editor])assert.match(hash,sha);
  if(!android)assert.equal(pkg.binary,pkg.editor);
  if(editor){
    const native=local('../../native/'+(android?'SpinonActivity.java':'ios.mm')).toString();
    const hashes=fixture(platform,native,'event').hashes;
    if(key==='duplicate-editor-android'){
      hashes.source='e9ae32db092c1f45a79af6b0de4318a08f764fbb4a13a43ec6c547d07281cb33';
      hashes.fixture='1ed19c7e48b257ee603b8973f22bc51c8c1865cef809777695ad4418090f4be4';
    }
    assert.deepEqual(entry.hashes,{...hashes,binary:pkg.editor});
    assert.deepEqual(entry.inputs,{'App.jsx':digest(local('Editor.jsx')),'App.css':digest(local('../keyboard/App.css'))});
  }else{
    assert.equal(entry.binary,pkg.binary);
    assert.equal(entry.dex,android?pkg.editor:undefined);
  }
  return pkg.editor;
}

function capture(name,platform,labels,value,focus){
  const row=json(name),image=read(name+'.png');
  const web=platform==='web',android=platform==='android';
  const device=devices.get(platform);
  assert.equal(image.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.equal(row.png,digest(image));
  const size=device.viewport.map(v=>Math.round(v*device.scale));
  assert.deepEqual([image.readUInt32BE(16),image.readUInt32BE(20)],size);
  const controls=row.tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
  assert.deepEqual(controls.map(r=>r.label),labels,name);
  const field=controls[1];
  assert.equal(field.tag??field.role,web?'input':android?'android.widget.EditText':'AXTextField');
  assert.equal(field.value,value,name);
  assert.equal(field.enabled,true);
  if(android)assert.equal(field.focused,focus);
  for(const control of controls){
    const {x,y,width,height}=control.frame;
    const [w,h]=android?size:device.viewport;
    assert.ok(x>=0&&y>=0&&width>0&&height>0&&x+width<=w+1&&y+height<=h+1,name);
  }
  if(web){
    const text=read(name+'.png.txt');
    assert.equal(digest(text),row.snapshot);
    assert.ok(text.includes('textbox "Code"'));
    for(const label of labels.filter(l=>l!=='Code'))assert.ok(text.includes('StaticText "'+label+'"'));
  }else assert.equal(row.snapshot,undefined);
  screens++;
  return row;
}

const edits=[
  ['1','1_1-1','0-1'],
  ['2','2_1-1','0-0'],
  ['A💙B','32_1-1','0-1'],
  ['A💙B4','A💙B4_5-5','1-3'],
  ['A5B4','A5B4_2-2','2-2'],
];
function ordinary(framework,bundler,platform,prefix=''){
  const key=prefix+[framework,bundler,platform].join('-');
  const host=build(key,framework,bundler,platform);
  const web=platform==='web',old=prefix==='before-';
  if(!web&&!prefix)programs.add(host);
  const first=old?'Missing 0':'Checked '+Number(web&&framework!=='react');
  capture(key+'/0',platform,['Editor','Code','Log 0 '+first,'State -'],'',false);
  for(let n=1;n<=6;n++){
    let [value,input,request]=edits[Math.min(n,5)-1];
    let log='Log '+n+' '+(n===5?'CTAF':'CTABF')+' '+n+' '+input+' '+request;
    if(old){
      const raw=['1','12','123','A💙B4','A💙B45','A💙B456'][n-1];
      value=n===3?'A💙B':raw;
      log='Log '+n+' M '+n+' '+raw+'_x -';
    }else if(n===6){
      log=prefix?'Log 7 CTMBF 6 A5B4_x -':'Log 6 CTF 5 - -';
    }
    const field=web&&framework==='svelte'&&n===6?'A56B4':value;
    capture(key+'/'+n,platform,['Editor','Code',log,'State '+value],field,true);
  }
  return host;
}

const ordinaryDex=new Set();
for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['web','android','ios']){
    const code=ordinary(framework,bundler,platform);
    if(platform==='android')ordinaryDex.add(code);
  }
}
assert.equal(ordinaryDex.size,1);
assert.equal(programs.size,7);
for(const platform of ['android','ios'])ordinary('react','vite',platform,'before-');
assert.notEqual(bundles.get('beforereact-vite')[0].sha256,bundles.get('app-react-vite')[0].sha256);
const duplicate=ordinary('vue','vite','android','duplicate-');
const diagnostic=ordinary('vue','vite','android','diagnostic-');
assert.equal(new Set([...ordinaryDex,duplicate,diagnostic]).size,3);
const notes=read('composing-logcat.txt').toString();
assert.match(notes,/after A56B4 same=false.*syncing=false[\s\S]*after A5B4 same=false.*syncing=true[\s\S]*after A5B4 same=true.*composing=0 syncing=false[\s\S]*BaseInputConnection\.setComposingText\(/);

function editor(platform,old=false){
  const android=platform==='android',key=(old?'duplicate-':'')+'editor-'+platform;
  const code=build(key,'react','vite',platform);
  assert.ok(!ordinaryDex.has(code));
  const end=android?'녕':'한';
  let value='',flags='',revision=1,position=0;
  for(const {step,insert} of editorSteps(platform)){
    const composing=['mark','same','other'].includes(step);
    if(insert&&(step!=='same'||old)){
      flags+=Number(composing);
      revision++;
      value=({range:'0',replace:'한',insert:'한2',tail:'한2끝',
        mark:'한2끝한',same:'한2끝한',other:'한2끝녕',echo:'한Q끝'+end})[step];
      position=step==='echo'?2:value.length;
    }
    const tick=step==='refresh'||step==='repeat';
    if(tick)revision++;
    const [anchor,caret]=({range:[0,1],finish:[1,2],move:[2,3],refresh:[2,3],
      repeat:android?[1,0]:[0,1]})[step]??[position,position];
    const focus=!android&&!tick;
    const labels=['Selection','Code','State '+flags.length+' '+value+' '+Number(tick),
      'Input '+position+'-'+position+' '+flags,'Tick','Repeat'];
    const row=capture(key+'/'+step,platform,labels,value,focus);
    const expected={original:true,ready:true,app:value,value,step,revision,anchor,caret,focus,
      action:0,type:android?1:0,start:composing?3:-1,end:composing?4:-1};
    assert.deepEqual(row.field,expected,key+'/'+step);
    assert.deepEqual(row.sample,expected,key+'/'+step+'/first');
  }
  return code;
}

assert.notEqual(editor('android',true),editor('android'));
editor('ios');
assert.deepEqual(new Set(Object.keys(payload)),apps);
assert.equal(apps.size,19);
assert.equal(screens,188);
assert.deepEqual(new Set(readdirSync(root,{recursive:true,withFileTypes:true})
  .filter(f=>!f.isDirectory()&&!f.name.endsWith('.md')).map(f=>relative(root,join(f.parentPath,f.name)))),files);
console.log('한 줄 입력 전파 · 일반 앱 18개, 변경 전과 진단 4개, 편집기 3개, 화면 '+screens+'개 확인');
