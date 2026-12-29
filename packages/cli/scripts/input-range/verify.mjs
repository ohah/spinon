// 앱 상태, 화면에 실제로 노출된 편집값과 OS 편집기의 선택 범위를 대조한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';
import {inputSteps} from './steps.mjs';

import {beforeRead,rangeEditor} from '../burst/recorded-host.mjs';

const root=process.argv[2];
const recordedCopy=process.argv[3]==='--recorded-range';
assert.ok(process.argv.length===3||process.argv.length===4&&recordedCopy);
const local=file=>readFileSync(new URL(file,import.meta.url));
const read=file=>readFileSync(join(root,file));
const json=file=>JSON.parse(read(file+'.json'));
const payload=json('payload');
const devices=new Map(),bundles=new Map();
const hash=/^[0-9a-f]{64}$/;
const versions={android:/^17$/,ios:/^iOS 26\.2$/,web:/HeadlessChrome\/159\./};
let screens=0;
function capture(path){
  const row=json(path),png=read(path+'.png');
  assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.equal(row.png,digest(png));
  screens++;
  return row;
}

function build(key,p,b,mode){
  const data=json(key+'/build');
  const {app,...device}=data.device;
  assert.match(device.version,versions[p]);
  if(!devices.has(p))devices.set(p,device);
  assert.deepEqual(device,devices.get(p));
  const web=p==='web',editor=mode==='editor';
  const report=editor?data:data.report;
  assert.equal(data.platform,p);
  assert.equal(report.bundler,b);
  if(!editor){
    assert.equal(data.phase,mode);
    assert.deepEqual([report.mode,report.renderer,report.platform,report.execution],
      ['production','document',p,web?'browser':'spinon-js-runtime']);
    assert.deepEqual(report.diagnostics,[]);
    assert.ok(report.modules.includes('App.jsx'));
  }
  assert.deepEqual(report.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of report.files){
    assert.match(f.sha256,hash);
    assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  const id=(['before','after'].includes(mode)?'buttons':mode)+(web?'-web-':'-mobile-')+b;
  if(!bundles.has(id))bundles.set(id,report.files);
  assert.deepEqual(report.files,bundles.get(id));
  if(web){
    assert.equal(app,undefined);
    return;
  }
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  const native=payload[key];
  for(const field of ['app','editor','host'])assert.match(native[field],hash);
  assert.deepEqual(native.files,report.files);
  if(p==='ios')assert.equal(native.app,native.host);
  if(!editor)assert.equal(data.binary,native.app);
  else{
    const host=local('../../native/'+(p==='android'?'SpinonActivity.java':'ios.mm')).toString();
    const source=rangeEditor(recordedCopy?beforeRead:root,p,fixture(p,host,'range').hashes);
    assert.deepEqual(data.hashes,{...source,binary:native.editor});
    assert.deepEqual(data.inputs,{'App.jsx':digest(local('Editor.jsx')),'App.css':digest(local('../keyboard/App.css'))});
  }
}

function screen(rows,p,value,count,tick,label,focus){
  const fields=rows.filter(r=>r.label==='Code');
  assert.equal(fields.length,1);
  const [el]=fields;
  assert.equal(el.role,p==='ios'?'AXTextField':'android.widget.EditText');
  assert.ok(el.enabled&&el.frame.width>0&&el.frame.height>0);
  assert.equal(el.value,value);
  if(p==='android')assert.equal(el.focused,focus);
  const labels=rows.map(r=>r.label);
  assert.ok(labels.includes('Selection'));
  assert.deepEqual(labels.filter(s=>s?.startsWith('State ')),['State '+count+' '+(value||'-')+' '+tick]);
  if(label)assert.ok(labels.includes(label));
}

const focused=[['',0,0],['a💙bc',1,3],['a7bc',1,1],['a27bc',2,5],['a29',3,3]];
const clicks=[['a💙bc',5,5],['a💙bc',1,3],['a💙bc',1,3],['a한bc',2,2],
  ['a한bc',1,1],['a2한bc',2,2],['a2한bc',2,5],['a2끝',3,3]];
const request=['Ready','Requested 1 3','Requested 1 3','Requested 3 1','Requested 2 99'];
function webCases(b){
  for(const phase of ['focused','buttons']){
    const key=phase+'/web-'+b,typing=phase==='focused';
    build(key,'web',b,phase);
    for(const [i,[value,start,end]] of (typing?focused:clicks).entries()){
      const path=key+'/'+i;
      const row=capture(path);
      const count=typing?i:[0,0,0,1,1,2,2,3][i];
      const state='State '+count+' '+(value||'-')+' '+Number(i>=(typing?1:2));
      const extra=typing?[]:[request[[0,1,2,2,3,3,4,4][i]]];
      assert.equal(row.step,(typing?['ready','0','7','2','9']:['ready',0,3,'한',1,'2',2,'끝'])[i]);
      assert.deepEqual(row.field,[value,start,end,'none',typing?i>0:[3,5,7].includes(i),'Selection',state,...extra]);
      const tree=read(path+'.png.txt');
      assert.equal(digest(tree),row.snapshot);
      assert.ok(tree.includes('textbox "Code"')&&tree.includes(state));
    }
  }
  const rows=json('buttons/web-'+b+'/ranges');
  let index=0;
  for(const value of ['abcd','a💙c','한글',''])for(const context of ['detached','blurred','focused','readOnly','disabled']){
    for(const args of [[1,3],[3,1],[1,1],[2,4],[0,20],[2,3,'backward'],[0,1,'foo'],[-1,1],[1,-1],[1.6,3.7],[null,null],[1],[]]){
      const error=args.length<2?'TypeError':null;
      const end=Math.min(args[1]>>>0,value.length),start=Math.min(args[0]>>>0,end);
      const focus=context==='focused';
      const direction=args[2]==='backward'?(focus&&start===end?'forward':'backward'):'none';
      assert.deepEqual(rows[index++],{value,context,args,error,selected:[start,end,direction],focused:focus,events:[]});
    }
  }
  assert.equal(rows.length,index);
}

function driven(p){
  const key='editor-'+p;
  build(key,p,'vite','editor');
  const android=p==='android';
  const reverse=android?[1,0]:[0,1];
  const ranges=[[1,3],[1,1],[2,5],[3,3],[4,4],[1,2],reverse,[2,3],[2,3],reverse];
  assert.deepEqual(inputSteps.map(r=>r.step),['range','replace','insert','tail','mark','finish','echo','move','refresh','repeat']);
  for(const [i,{step}] of inputSteps.entries()){
    const row=capture(key+'/'+step);
    const value=['a💙bc','a한bc','a2한bc','a2끝','a2끝한','a2끝한'][i]||'aQ끝한';
    const count=[1,2,3,4,5,5,6,6,6,6][i];
    const [anchor,caret]=ranges[i];
    const expected={step,original:true,app:value,value,anchor,caret,ready:true,
      start:i===4?3:-1,end:i===4?4:-1,action:0,type:android?1:0,
      focus:!android&&i<8,revision:[2,3,4,5,6,6,7,7,8,9][i]};
    assert.deepEqual(row.field,expected,p+'/'+step);
    // iOS에서 조합 종료와 같은 차례에 읽은 표본은 다음 UI 차례에 선택을 반영한다.
    if(!android&&step==='finish'&&row.sample.anchor===4)assert.deepEqual(row.sample,{...expected,anchor:4,caret:4});
    else assert.deepEqual(row.sample,expected);
    screen(row.tree,p,value,count,Number(i>=8),'Checked',expected.focus);
  }
}

assert.equal(Object.keys(payload).length,12);
assert.equal(new Set(Object.values(payload).map(v=>v.host)).size,12);
for(const b of ['vite','rspack'])webCases(b);
for(const p of ['android','ios']){
  build('before-'+p,p,'rspack','before');
  for(const step of ['ready','missing']){
    screen(capture('before-'+p+'/'+step).rows,p,'a💙bc',0,0,step==='ready'?'Ready':'Missing',false);
  }
  for(const b of ['vite','rspack']){
    const key=p+'-'+b;
    build('buttons/'+key,p,b,'after');
    for(const [i,label] of ['ready','middle','tick','reverse','tail'].entries()){
      screen(capture('buttons/'+key+'/'+label).rows,p,'a💙bc',0,Number(i>=2),request[i],false);
    }
    build('focused/'+key,p,b,'focused');
    for(const [i,[value]] of focused.entries()){
      screen(capture('focused/'+key+'/'+(i?'edit'+(i-1):'ready')).rows,p,value,i,Number(i>0),null,i>0);
    }
  }
  driven(p);
}
for(const mode of ['buttons','focused'])for(const type of ['web','mobile']){
  const data=b=>bundles.get(mode+'-'+type+'-'+b)[0].sha256;
  assert.notEqual(data('vite'),data('rspack'));
}
const code=key=>payload[key].editor;
for(const mode of ['buttons','focused'])for(const b of ['vite','rspack']){
  assert.equal(code(mode+'/android-'+b),code('buttons/android-vite'));
}
assert.equal(new Set(['before-android','buttons/android-vite','editor-android'].map(code)).size,3);
assert.equal(screens,90);
console.log('U06 앱 지정 선택 · 웹 위치 260건씩, 모바일 앱 12개, 화면 '+screens+'개 확인');
