// 같은 앱에서 브라우저가 다시 지정한 클릭과 문서 앱이 취소한 클릭을 구분한다.
import assert from 'node:assert/strict';
import {originalCli,originalHash} from './terminal/archive.mjs';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';

const [path,mode,source]=process.argv.slice(2);
assert.ok(path&&(mode==='--verify'||mode==='--record'&&source));
const root=resolve(path);
const read=file=>readFileSync(new URL(file,import.meta.url));
const pin=names=>Object.fromEntries(names.map(name=>[name,digest(read(name))]));
const app=['App.jsx','App.css','spinon.json'];
const inputs={baseline:'d62e5e671460d6bbfb37c2b0e72fdab88462e2a0',
  files:pin([...app,'web.mjs'].map(n=>'../gesture/'+n)),...pin(['dev.mjs','App.vue','App.svelte','../../src/web-touch.mjs','../../../platform/src/touch.mjs'])};
const steps=['pan','two','first','during','ready','fresh','removed'];
const record=mode==='--record';
// 격리된 사본에서도 2026-12-29에 보관한 입력 원문만 당시 코드로 다시 빌드한다.
const archived=!record&&digest(readFileSync(join(root,'inputs.json')))==='c8c10bdee9dc7ced8938dd5db52a54bb4dc955702a302c12cfb7cb84661d40b9';
if(archived){
  inputs['../../../platform/src/touch.mjs']=originalHash;
  // 당시 실행한 수집기의 원문을 대조한다. 새 기록에는 현재 수집기를 쓴다.
  inputs['dev.mjs']=digest(read('terminal/dev-2026-12-29.mjs.txt'));
}
const load=file=>JSON.parse(readFileSync(file));
const save=(file,obj)=>writeFileSync(file,JSON.stringify(obj,null,2)+'\n',{flag:'wx'});
if(record){
  mkdirSync(root,{mode:0o700});
  save(join(root,'inputs.json'),inputs);
}
assert.deepEqual(load(join(root,'inputs.json')),inputs);

function validate(records,protectedTap){
  assert.deepEqual(records.map(s=>s.action),steps);
  const regular=['touchstart','touchend','click'];
  const kinds=[['touchstart','touchmove','touchcancel'],['touchstart','touchstart','touchend','touchend'],
    regular,protectedTap?['touchstart']:['touchstart','click'],[],regular,regular];
  const step=text=>{
    assert.match(text,/^대상 (0|[1-9]\d?)$/);
    return Number(text.slice(3));
  };
  for(const [i,{lines,events}] of records.entries()){
    const middle=i>=3&&!protectedTap?1:0;
    const index=step(lines[2]);
    assert.deepEqual(lines,['터치 확인','호출 '+Number(i>=2)+' '+middle+' '+Number(i>=5),
      '대상 '+index,i<2?'처음':i<4?'교체':'최종']);
    if(i<2)assert.equal(index,0);
    else if(i<4)assert.ok(index>0&&index<81);
    else assert.equal(index,81);
    assert.deepEqual(events.map(e=>e[0]),kinds[i]);
    for(const [j,[type,trusted,contacts,label,target]] of events.entries()){
      assert.equal(trusted,true);
      assert.equal(contacts,i===1?[1,2,1,0][j]:Number(type==='touchstart'||type==='touchmove'));
      assert.equal(label,i<=2?'처음':i===3?'교체':'최종');
      if(i!==3)assert.equal(step(target),i<3?0:81);
    }
  }
  const during=records[3];
  const start=step(during.events[0][4]);
  assert.ok(start>step(records[2].lines[2])&&step(during.lines[2])>start);
  if(!protectedTap){
    const click=step(during.events[1][4]);
    assert.ok(click>start&&click<=step(during.lines[2]));
  }
}

function project(framework){
  const entry='App.'+(framework||'jsx');
  const config=JSON.parse(read('../gesture/spinon.json'));
  if(framework)Object.assign(config,{entry,framework});
  return {'App.css':read('../gesture/App.css'),[entry]:read(framework?entry:'../gesture/App.jsx'),
    'spinon.json':JSON.stringify(config)};
}

function rebuild(bundler,setting,framework){
  const temp=mkdtempSync(join(tmpdir(),'spinon-same-button-'));
  try{
    for(const [name,data] of Object.entries(project(framework)))writeFileSync(join(temp,name),data);
    const config=join(temp,'spinon.json');
    if(setting)writeFileSync(config,JSON.stringify({...load(config),webButtonTaps:setting}));
    const out=join(temp,'web');
    const cli=archived?originalCli(temp):fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
    const run=execFileSync(process.execPath,[cli,'build','--platform','web','--project',temp,
      '--out',out,'--bundler',bundler,'--json']);
    const {data}=JSON.parse(run);
    assert.deepEqual(data.files.map(f=>f.name),['app.js','app.js.map','index.html']);
    for(const f of data.files){
      const bytes=readFileSync(join(out,f.name));
      assert.equal(f.sha256,digest(bytes));
      assert.equal(f.bytes,bytes.length);
    }
    const map=load(join(out,'app.js.map'));
    for(const [name,file] of [['web-touch','../../src/web-touch.mjs'],['touch','../../../platform/src/touch.mjs']]){
      const id='spinon/'+name+'.mjs';
      assert.equal(map.sources.filter(s=>s===id).length,setting==='browser'?0:1);
      if(setting!=='browser')assert.equal(digest(map.sourcesContent[map.sources.indexOf(id)]),inputs[file]);
    }
    return data.files;
  }finally{rmSync(temp,{recursive:true,force:true});}
}

for(const bundler of ['vite','rspack']){
  const current=rebuild(bundler);
  const legacy=rebuild(bundler,'browser');
  assert.deepEqual(rebuild(bundler,'same-button'),current);
  assert.notEqual(current[0].sha256,legacy[0].sha256);
  for(const version of ['before','after','browser','vue','svelte']){
    const framework=['vue','svelte'].includes(version)?version:undefined;
    const guarded=version==='after'||!!framework;
    const folder=join(root,version,bundler);
    const file=join(folder,'web.json');
    if(record){
      const origin=join(source,version,bundler);
      const input=join(origin,'app');
      const {'spinon.json':json,...sources}=project(framework);
      for(const [name,data] of Object.entries(sources))assert.deepEqual(readFileSync(join(input,name)),data);
      const config=JSON.parse(json);
      if(version==='browser')config.webButtonTaps='browser';
      assert.deepEqual(load(join(input,'spinon.json')),config);
      mkdirSync(folder,{recursive:true});
      for(const name of ['web.json',...steps.map(s=>s+'.png')])
        copyFileSync(join(origin,'result',name),join(folder,name));
      save(join(folder,'images.json'),Object.fromEntries(steps.map(s=>[s,digest(readFileSync(join(folder,s+'.png')))])));
    }
    const saved=load(file);
    assert.equal(saved.product,'Chrome/159.0.8154.113');
    assert.equal(saved.bundler,bundler);
    assert.deepEqual(saved.files,framework?rebuild(bundler,undefined,framework):guarded?current:legacy);
    validate(saved.records,guarded);
    const images=load(join(folder,'images.json'));
    assert.deepEqual(Object.keys(images),steps);
    for(const name of steps){
      const bytes=readFileSync(join(folder,name+'.png'));
      assert.equal(digest(bytes),images[name]);
      assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    }
    assert.deepEqual(readdirSync(folder).sort(),['images.json','web.json',...steps.map(s=>s+'.png')].sort());
  }
  console.log(bundler,'변경 전과 browser의 재지정 1회, React·Vue·Svelte 기본값 0회, 전체 35단계');
}

const dev=join(root,'dev');
if(record)mkdirSync(dev);
for(const bundler of ['vite','rspack'])for(const chunks of [false,true])for(const setting of ['default','browser']){
  const key=bundler+'-'+(chunks?'chunks':'single')+'-'+setting;
  const path=join(dev,key+'.json');
  if(record)copyFileSync(join(source,'dev',key,'tap.json'),path);
  const {rows,...metadata}=load(path);
  assert.deepEqual(metadata,{bundler,chunks,setting,product:'Chrome/159.0.8154.113'});
  assert.equal(rows.length,2);
  const [first,held]=rows;
  assert.equal(first.start,'대상 0');
  assert.equal(first.replaced,false);
  assert.equal(held.replaced,true);
  assert.deepEqual(first.events,[['pointerdown','touch',true,'처음'],['click','touch',true,'처음']]);
  assert.deepEqual(held.events,[['pointerdown','touch',true,'교체'],
    ...(setting==='browser'?[['click','touch',true,'교체']]:[])]);
  function phase(value){
    assert.match(value,/^대상 [1-9]\d?$/);
    const n=Number(value.slice(3));
    assert(n<81);
    return n;
  }
  for(const row of rows){
    assert.equal(row.lines.length,3);
    assert.equal(row.lines[0],'터치 확인');
    assert.equal(row.lines[1],row===held&&setting==='browser'?'호출 1 1 0':'호출 1 0 0');
  }
  assert(phase(first.lines[2])<=phase(held.start)&&phase(held.start)<phase(held.lines[2]));
}
console.log('개발 서버 단일 및 청크 8회, 시작 버튼 유지와 교체 확인');
