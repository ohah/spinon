import assert from 'node:assert/strict';
import {recordedHost} from '../../burst/recorded-host.mjs';
import {verifyFrames} from '../../burst/verify-frames.mjs';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';

const root=fileURLToPath(new URL('../../../../../',import.meta.url));
const dir=process.argv[2];
assert.equal(process.argv.length,3);
const index=JSON.parse(readFileSync(join(dir,'index.json')));
const base='packages/cli/scripts/';
const inputs=[
  'button-name/transitions/Inspector.java','button-name/transitions/check.sh',
  'button-name/App.jsx','button-name/App.css','button-name/spinon.json',
  'android-link/Inspector.java','android-link/check.sh','android-link/AndroidManifest.xml',
].map(f=>base+f);
const hash=p=>digest(readFileSync(join(root,p)));
assert.deepEqual(index.inputs,Object.fromEntries(inputs.map(p=>[p,hash(p)])));
assert.equal(index.before,'500d68f3de6faba2e1ca3bc16baf809bd1630dd975e40a1a6a9330e635db6af0');
assert.equal(index.after,recordedHost(dir,'android',hash('packages/cli/native/SpinonActivity.java')));
assert.notEqual(index.after,index.before);
const expected=['Continue',null,null,'Fallback','Space','','Named'];
const stages=['before','after'];
const errors={before:[0,0,0,0],after:[0,0,0,0]};
const follow={before:[0,0,0,0],after:[0,0,0,0]};
const verified=new Set();

function load(file) {
  const bytes=readFileSync(join(dir,file));
  assert.equal(index.files[file],digest(bytes));
  verified.add(file);
  if(file.endsWith('.png')){
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    return;
  }
  const result=/^INSTRUMENTATION_RESULT: observation=(.*)\nINSTRUMENTATION_CODE: 0\n?$/.exec(bytes.toString());
  assert(result);
  return result[1].trim();
}

function original(text,stage){
  let remaining=text;
  for(const [i,name] of expected.entries()){
    const line=/^단계 ([0-6]) 호출 ([01]) first=\[([^\]]*)\] \[([^\]]*)\] \[([^\]]*)\] \[([^\]]*)\]( action=1| stale=0)? ?/.exec(remaining);
    assert(line);
    assert.equal(+line[1],i);
    assert.equal(+line[2],i?1:0);
    assert.equal(line[7],i===0?' action=1':i<=2?' stale=0':undefined);
    line.slice(3,7).forEach((v,n)=>{
      assert(expected.map(String).includes(v));
      if(v!==String(name))errors[stage][n]++;
    });
    remaining=remaining.slice(line[0].length);
  }
  assert.equal(remaining,'');
}

function observed(text,stage){
  const [rows,events]=JSON.parse(text);
  assert.equal(rows.length,7);
  let previous=0;
  for(const [at,flag] of events){
    assert(Number.isSafeInteger(at)&&at>=previous);
    assert(Number.isSafeInteger(flag)&&flag>=0);
    previous=at;
  }
  previous=0;
  for(const [i,row] of rows.entries()){
    assert.equal(row.length,i<3?5:4);
    if(i<3)assert.equal(row[4],i===0);
    const last=previous;
    for(const [n,sample] of row.slice(0,4).entries()){
      const [begin,end,step,name]=sample;
      assert.equal(sample.length,4);
      assert.equal(step,i);
      assert(Number.isSafeInteger(begin)&&Number.isSafeInteger(end)&&begin>=previous&&end>=begin);
      if(n===3)assert(begin-previous>=250);
      previous=end;
      assert(expected.includes(name));
      if(name!==expected[i])follow[stage][n]++;
    }
    if(i===1||i>=3){
      const changes=events.filter(([at])=>at>=last&&at<=previous);
      assert.equal(changes[0]?.[1],stage==='before'?4:1);
    }
  }
}

const apk=new Set();
for(const bundler of ['vite','rspack']){
  for(const stage of stages){
    const key=stage+'/'+bundler;
    for(let i=1;i<=4;i++){
      original(load(key+'/'+i+'-observation.txt'),stage);
      load(key+'/'+i+'-end.png');
      if(i<=2){
        observed(load(key+'/probe-'+i+'-observation.txt'),stage);
        load(key+'/probe-'+i+'-end.png');
      }
    }
  }
  const a=index.builds['before/'+bundler];
  const b=index.builds['after/'+bundler];
  assert.deepEqual(a.files,b.files);
  const prefix='neighbors/'+bundler+'/';
  verifyFrames(join(dir,prefix,'frames'),bundler,'strict','android');
  assert.equal(load(prefix+'history.txt'),
    '처음 목록 heading=1 paneTitle=1 상세 42 heading=1 paneTitle=1 상세 43 heading=1 paneTitle=1 처음 목록 heading=1 paneTitle=1');
  assert.equal(load(prefix+'record.txt'),
    '기록 없음=android.widget.TextView 목록 없음 번호=android.widget.EditText 입력 73=android.widget.TextView 저장=android.widget.Button 참가자 73=android.widget.TextView 저장=android.widget.Button ListView[1×1] row=0 다시 쓰기=android.widget.TextView android.text.style.AccessibilityClickableSpan[0,5) 기록 없음=android.widget.TextView 저장=android.widget.Button 목록 없음');
  for(const item of [a,b,index.builds[prefix+'history'],index.builds[prefix+'record']]){
    assert.deepEqual(item.diagnostics,item===index.builds[prefix+'history']
      ? [{kind:'browser-global',api:'window',file:'App.jsx',line:21,column:14}] : []);
    assert.deepEqual(item.files.map(f=>f.name),['app.js','app.js.map','shell.html']);
    for(const file of item.files){
      assert(Number.isSafeInteger(file.bytes)&&file.bytes>0);
      assert.match(file.sha256,/^[a-f0-9]{64}$/);
    }
    assert.match(item.apk,/^[a-f0-9]{64}$/);
    apk.add(item.apk);
  }
}
assert.equal(verified.size,52);
assert.equal(Object.keys(index.files).length,52);
assert.equal(apk.size,8);
console.log('최초와 후속 불일치',errors,'별도 진단',follow);
assert.deepEqual(follow,{before:[4,1,0,0],after:[0,0,0,0]});
assert.deepEqual(errors,{before:[15,0,0,0],after:[0,0,0,0]});
