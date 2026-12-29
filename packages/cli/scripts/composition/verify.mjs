// 검증 사본의 조합 상태와 일반 앱에서 OS를 통해 넣은 입력을 따로 판정한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from './fixture.mjs';
import {fileURLToPath} from 'node:url';
import {beforeRange,beforeSelection,recordedEditor} from '../burst/recorded-host.mjs';

const root=resolve(process.argv[2]);
const mode=process.argv[3];
assert.ok(process.argv.length===3||process.argv.length===4&&['--current','--recorded','--recorded-readonly'].includes(mode));
const selection=fileURLToPath(new URL('../../../../spec/internal/evidence/u06-selection-2026-12-29/composition',import.meta.url));
const readOnlyCopy=mode==='--recorded-readonly';
const reference=readOnlyCopy?join(beforeRange,'composition'):root;
const current=readOnlyCopy||mode==='--current'||(!mode&&root===selection);
const archived=fileURLToPath(new URL('../../../../spec/internal/evidence/u06-composition-end-2026-12-29',import.meta.url));
const recorded=mode==='--recorded'||(!mode&&root===archived);
const archivedFixtures={
  android:'51a8455e403be87276f9bca52fd966c760a161737b1fa6efeeb52036e72b57f4',
  ios:'59fc16b047e210c8e4b580bbee37e8147cb341815878b546a4e74a126e0b51db',
};
const local=name=>readFileSync(new URL(name,import.meta.url));
const read=(folder,key)=>JSON.parse(readFileSync(join(folder,key+'.json'),'utf8'));
const inputs={'App.jsx':digest(local('App.jsx')),'App.css':digest(local('../keyboard/App.css'))};
// 기준 0d5bb71c4의 원본과 같은 구동 코드를 넣은 사본이다.
const original={
  android:{source:'8ccc023c7330e0341a7cb86b28290968e3fdf2e59037f249006f3b1db42798d9',
    fixture:'ff290ff8560d30d4209c67bfd57bbfafea5607ff5bc7b4ea5ee2ae043ebc110c'},
  ios:{source:'bbba667726321e549d5885c7c046a052625f417ccfc9afd9480ee691956d2bf2',
    fixture:'7bc5ed3dcca59121b17ca2c33b0442c73fb7f7de71cc4a6f2864506723309741'},
};
const files=new Map(), devices=new Map(), binaries=new Map();
let screens=0;
function build(folder,platform,kind,before){
  const android=platform==='android',marked=kind==='marked';
  const data=read(folder,'build');
  const {binary,...hashes}=data.hashes;
  const name=android?'SpinonActivity.java':'ios.mm';
  const now=fixture(platform,local('../../native/'+name).toString()).hashes;
  const expected=before?{...original[platform],driver:now.driver}:recorded?
    {source:beforeSelection[platform],driver:now.driver,fixture:archivedFixtures[platform]}:recordedEditor(reference,platform,now,false);
  assert.deepEqual(hashes,marked?expected:{source:expected.source});
  assert.match(binary,/^[0-9a-f]{64}$/);
  const key=[platform,marked,before].join('/');
  for(const [other,values] of binaries)if(key!==other)assert(!values.has(binary));
  if(!binaries.has(key))binaries.set(key,new Set());
  binaries.get(key).add(binary);
  assert.equal(data.platform,platform);
  assert.equal(data.bundler,marked?'vite':kind);
  assert.deepEqual(data.inputs,inputs);
  assert.deepEqual(data.files.map(f=>f.name),['app.js','app.js.map','shell.html']);
  for(const f of data.files){
    assert.match(f.sha256,/^[0-9a-f]{64}$/);
    assert(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  if(!files.has(data.bundler))files.set(data.bundler,data.files);
  assert.deepEqual(data.files,files.get(data.bundler));
  const {app,...device}=data.device;
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.equal(device.version,android?'17':'iOS 26.2');
  if(android)assert.equal(device.sdk,'37');
  if(!devices.has(platform))devices.set(platform,device);
  assert.deepEqual(device,devices.get(platform));
}

function screen(folder,platform,step,value,status){
  const record=read(folder,step);
  const png=readFileSync(join(folder,step+'.png'));
  assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  assert.equal(digest(png),record.png);
  const {tree}=record;
  const android=platform==='android';
  const editors=tree.filter(r=>r.role===(android?'android.widget.EditText':'AXTextField'));
  assert.equal(editors.length,1);
  const [input]=editors;
  assert.equal(input.label,'Code');
  assert.equal(input.value,value);
  assert.equal(input.enabled,true);
  if(android)assert.equal(input.focused,!!value&&!record.field);
  assert.deepEqual(tree.filter(r=>r.label?.startsWith('State ')).map(r=>r.label),['State '+status]);
  assert.equal(tree.filter(r=>r.label==='Reset'&&r.enabled).length,1);
  screens++;
  return record;
}

function markedSteps(folder,platform,before){
  const android=platform==='android';
  // 단계, 화면에 남을 값, 조합 시작, 앱 원문, 제어 값, 편집 횟수, 이메일 키보드 여부
  const rows=[
    ['start','',-1,'','',0,false],
    ['first','ㅎ',0,'ㅎ','H',1,false],
    ['second','한',0,'한','K',2,false],
    ['finish',before&&android?'한':'K',-1,'한','K',before&&!android?3:2,!before||!android],
  ];
  if(!before)rows.push(
    ['again','K중',1,'K중','KM',3,true],
    ['race','KM끝',-1,'K중끝','KM끝',4,false],
    ['same','KM끝원',3,'KM끝원','KM끝원',5,false],
    ['done','KM끝원',-1,'KM끝원','KM끝원',5,false],
    ['hint','K',0,'K','K',6,false],
    ['accept','K',-1,'K','K',6,true],
    ['draft','K중',1,'K중','KM',7,true],
    ['cancel','K',-1,'K','K',8,true],
    ['fast','KH',-1,'Kㅎ','KH',9,false],
    ['hold','KH한',2,'KH한','KHK',10,false],
    ['old','',-1,'','',0,false]);
  for(const [step,value,start,raw,app,count,email] of rows){
    const {field,sample}=screen(folder,platform,step,value,[count,raw||'-',app||'-'].join(' '));
    const original=step!=='old';
    const expected={step,original,app,value,start,end:start<0?-1:start+1,caret:value.length,
      focus:!android&&original,type:email?(android?33:7):(android?1:0),action:email?(android?6:9):0,
      revision:original?count+1:12,ready:true};
    assert.deepEqual(field,expected,platform+'/'+step);
    // 종료 콜백 안에서 채취한 첫 표본은 다음 UI 작업이 실행되기 전일 수 있다.
    if(!before&&(step==='finish'||step==='accept')&&sample.action===0){
      assert.deepEqual(sample,{...expected,value:step==='finish'?'한':'K',type:android?1:0,action:0});
    }else assert.deepEqual(sample,expected);
  }
  return rows.map(r=>r[0]);
}

function ordinary(folder,platform){
  const steps=['start','typed','reset','again'];
  for(const step of steps){
    const typed=step==='typed'||step==='again';
    const row=screen(folder,platform,step,typed?'73':'',typed?'2 73 73':'0 - -');
    assert.deepEqual(Object.keys(row).sort(),['png','tree']);
  }
  return steps;
}

for(const platform of ['android','ios'])for(const version of current?['after']:['before','after']){
  for(const kind of ['marked','vite','rspack']){
    const folder=join(root,version,kind,platform);
    build(folder,platform,kind,version==='before');
    const steps=kind==='marked'?markedSteps(folder,platform,version==='before'):ordinary(folder,platform);
    const names=['build.json',...steps.flatMap(s=>[s+'.json',s+'.png'])];
    assert.deepEqual(readdirSync(folder).sort(),names.sort());
  }
}
assert.notEqual(files.get('vite')[0].sha256,files.get('rspack')[0].sha256);
assert.equal(screens,current?46:70);
console.log(current?'U06 조합 회귀 편집기 30단계, 일반 앱 16단계 확인':'U06 조합 종료 전후 편집기 38단계, 일반 앱 32단계 확인');
