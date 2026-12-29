// 웹의 실제 범위, 앱이 읽은 위치, 편집기의 원본과 다음 입력값을 따로 대조한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';
import {inputSteps} from '../input-range/steps.mjs';

assert.equal(process.argv.length,3);
const root=resolve(process.argv[2]);
const local=file=>readFileSync(new URL(file,import.meta.url));
const files=new Set();
function bytes(file){
  files.add(file);
  return readFileSync(join(root,file));
}
const json=key=>JSON.parse(bytes(key+'.json'));
const payload=json('payload');
const digestPattern=/^[a-f0-9]{64}$/;
const devices=new Map(),bundles=new Map(),seen=new Set();
let screens=0;

function capture(key,web){
  const row=json(key);
  const image=bytes(key+'.png');
  assert.equal(image.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.equal(row.png,digest(image));
  if(web){
    const snapshot=bytes(key+'.png.txt');
    assert.equal(row.snapshot,digest(snapshot));
    assert.ok(snapshot.includes('textbox "Code"'));
    for(const r of row.rows.filter(r=>r.tag==='p'))assert.ok(snapshot.includes(r.label));
  }
  screens++;
  return row;
}

function build(key,p,b,phase){
  const web=p==='web',editor=phase==='editor';
  const row=json(key+'/build');
  const report=editor?row:row.report;
  assert.equal(row.platform,p);
  assert.equal(report.bundler,b);
  const {app,...device}=row.device;
  assert.match(device.version,web?/HeadlessChrome\/159\./:p==='ios'?/^iOS 26\.2$/:/^17$/);
  if(!devices.has(p))devices.set(p,device);
  assert.deepEqual(devices.get(p),device);
  if(!editor){
    assert.equal(row.phase,phase);
    assert.deepEqual([report.platform,report.mode,report.renderer,report.execution],[p,'production','document',web?'browser':'spinon-js-runtime']);
    assert.ok(report.modules.includes('App.jsx'));
    assert.deepEqual(report.diagnostics,[]);
  }
  assert.deepEqual(report.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of report.files){
    assert.match(f.sha256,digestPattern);
    assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  const group=(web?'web':editor?'editor':'app')+'-'+b;
  if(!bundles.has(group))bundles.set(group,report.files);
  assert.deepEqual(report.files,bundles.get(group));
  if(web){
    assert.equal(app,undefined);
    return;
  }
  seen.add(key);
  assert.match(app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
  const pkg=payload[key];
  for(const name of ['host','app','editor'])assert.match(pkg[name],digestPattern);
  assert.deepEqual(report.files,pkg.files);
  if(p==='ios')assert.deepEqual([pkg.host,pkg.editor],[pkg.app,pkg.app]);
  if(editor){
    const host=local('../../native/'+(p==='android'?'SpinonActivity.java':'ios.mm')).toString();
    const hashes=fixture(p,host,'range').hashes;
    // 817afafbf의 두 편집기 원본에만 조합 여부 전달 전의 호스트와 검증 사본을 적용한다.
    const [record,source,modified]=p==='android'?[
      '87921df3a95a868ce4ae669dfbca28efde61c6a4a3812a384e66d25ed950f179',
      '29b1e6491c2e1a06c240310908680805c4bd75ab3d0fb5d1c6603f1edb3ac44d',
      '42b7f1f625421a9d49585bf4090a9accba44448ba9eaa85aed8fd6d899a32ee5',
    ]:[
      '70ba78c0e76bdf3c164ddb400233962571995b6ea412739cf508f7b840c70857',
      '11823395b7cee5ae9b20f3e615b42683473073ec1df0ab3d8a9be1fc21bce073',
      'd2c7cae9eee7d0d61445549635674e6f946443760ebf0e91c0973b9313308016',
    ];
    if(digest(bytes(key+'/build.json'))===record)Object.assign(hashes,{source,fixture:modified});
    assert.deepEqual(row.hashes,{...hashes,binary:pkg.editor});
    assert.deepEqual(row.inputs,{'App.jsx':digest(local('Editor.jsx')),'App.css':digest(local('../keyboard/App.css'))});
  }else assert.equal(row.binary,pkg.app);
}

function shown(rows,p,value,labels,focused){
  const inputs=rows.filter(r=>r.label==='Code');
  assert.equal(inputs.length,1);
  const [input]=inputs;
  assert.equal(input.value,value);
  assert.ok(input.enabled&&input.frame.width>0&&input.frame.height>0);
  if(p==='web')assert.equal(input.tag,'input');
  else assert.equal(input.role,p==='ios'?'AXTextField':'android.widget.EditText');
  if(p==='android')assert.equal(input.focused,focused);
  const values=rows.map(r=>r.label);
  assert.ok(values.includes('Selection'));
  assert.deepEqual(values.filter(label=>/^(State |Input |Request |Live |Checked$)/.test(label)),labels);
}

const steps=[
  ['ready','',0,0,0],['key-0','a💙bc',1,1,3],['key-7','a7bc',2,2,2],
  ['key-left','a7bc',2,1,1],['key-2','a27bc',3,1,2],['key-9','a97bc',4,2,2],
];
function normal(p,b,phase){
  const key=[phase,p,b].join('-');
  build(key,p,b,phase);
  for(const [step,value,count,start,end] of steps){
    const row=capture(key+'/'+step,p==='web');
    const direction=count===1&&p!=='ios'?'backward':'none';
    const input=count===1?'1 1 none':'2 2 none';
    const request=count<=2?'1 3 backward':'1 2 none';
    const read=pos=>phase==='before'?'Missing':pos;
    shown(row.rows,p,value,[
      'State '+count+' '+(value||'-'),
      'Input '+(count?read(input):'-'),
      'Request '+(count?read(request):'-'),
      'Live '+read([start,end,direction].join(' ')),
    ],count>0);
    if(p==='web')assert.deepEqual(row.selection,[value,start,end,direction]);
  }
}

function editor(p){
  const key='editor-'+p,android=p==='android';
  build(key,p,'vite','editor');
  const reverse=android?[1,0]:[0,1];
  const ranges=[[1,3],[1,1],[2,5],[3,3],[4,4],[1,2],reverse,[2,3],[2,3],reverse];
  const counts=[1,2,3,4,5,5,6,6,6,6];
  const revisions=android?[2,3,4,5,7,8,9,10,11,13]:[2,3,4,5,7,8,10,11,12,14];
  assert.deepEqual(inputSteps.map(r=>r.step),['range','replace','insert','tail','mark','finish','echo','move','refresh','repeat']);
  for(const [i,{step}] of inputSteps.entries()){
    const row=capture(key+'/'+step,false);
    const [anchor,caret]=ranges[i];
    const value=['a💙bc','a한bc','a2한bc','a2끝','a2끝한','a2끝한'][i]||'aQ끝한';
    const expected={step,value,app:value,original:true,ready:true,anchor,caret,
      revision:revisions[i],focus:!android&&i<8,type:android?1:0,action:0,
      start:i===4?3:-1,end:i===4?4:-1};
    assert.deepEqual(row.field,expected,key+'/'+step);
    // 조합 종료와 커서 이동 직후에는 타이머가 앞선 위치를 표시한 표본도 있다.
    const first=i===5?{...expected,anchor:4,caret:4,revision:7}:
      i===7?{...expected,revision:revisions[6]}:expected;
    assert.deepEqual(row.sample,first,key+'/'+step+'/first');
    const live=[Math.min(anchor,caret),Math.max(anchor,caret),anchor>caret?'backward':'none'].join(' ');
    shown(row.tree,p,value,['State '+counts[i]+' '+value+' '+Number(i>=8),'Checked','Live '+live],expected.focus);
  }
}

function boundaries(){
  const expected=[];
  for(const active of [false,true]){
    const dir=active?'forward':'backward';
    const add=(...row)=>expected.push([active,...row]);
    add('empty',0,0,'none');
    add('attr',0,0,'none');
    add('reverse',1,3,'backward');
    add('same',1,3,'backward');
    add('start',4,4,dir);
    add('end',1,1,dir);
    add('direction',1,1,'none');
    add('range',1,5,'none');
    add('null',0,5,'none');
    add('forward',0,5,'forward');
    add('changed',0,active?0:5,'forward');
    add('other',null,null,null);
  }
  assert.deepEqual(json('chrome'),expected);
  for(const b of ['vite','rspack'])assert.deepEqual(json('after-web-'+b+'/bounds'),expected);
}
boundaries();
for(const p of ['web','android','ios']){
  if(p!=='web'){
    normal(p,'rspack','before');
    editor(p);
  }
  for(const b of ['vite','rspack'])normal(p,b,'after');
}
assert.deepEqual(new Set(Object.keys(payload)),seen);
assert.equal(new Set(Object.values(payload).map(v=>v.host)).size,8);
assert.equal(payload['after-android-vite'].editor,payload['after-android-rspack'].editor);
assert.equal(new Set(['before-android-rspack','after-android-vite','editor-android'].map(k=>payload[k].editor)).size,3);
for(const name of ['web','app'])assert.notEqual(bundles.get(name+'-vite')[0].sha256,bundles.get(name+'-rspack')[0].sha256);
assert.equal(screens,68);
assert.deepEqual(new Set(readdirSync(root,{recursive:true,withFileTypes:true})
  .filter(f=>!f.isDirectory()&&!f.name.endsWith('.md')).map(f=>join(f.parentPath,f.name).slice(root.length+1))),files);
console.log('한 줄 선택 조회 · Chrome 위치 24개, 일반 앱 8개, 편집기 2개, 화면 '+screens+'개 확인');
