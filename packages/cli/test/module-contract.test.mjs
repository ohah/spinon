import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {existsSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath,pathToFileURL} from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function fixture(t){
  const root=mkdtempSync(join(tmpdir(),'spinon-module-test-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const dir=join(root,'generated');
  const save=(file,data)=>writeFileSync(join(root,file),data);
  const config=options=>save('spinon.json',JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document',...options}));
  save('App.jsx','export default function App(){ return <div/>; }');
  save('client.cpp','// 전용 구현');
  const run=(...args)=>{
    const r=spawnSync(process.execPath,[cli,...args,'--project',root,'--json'],{encoding:'utf8'});
    const packet=JSON.parse(r.stdout);
    assert.equal(packet.ok,r.status===0);
    return packet;
  };
  const create=()=>run('bindings','--modules','--out',dir);
  const read=()=>import(pathToFileURL(join(dir,'modules.mjs')));
  return {root,dir,config,save,run,create,read};
}
const extension={name:'camera',api:'0.1.0',permissions:[],methods:['format','clear'],android:'client.cpp',ios:'client.cpp'};
const all={storageId:'trial_7',networkOrigin:'https://api.example.org',platformEvents:true,
  platformActions:{selection:true,cameraReason:'화면 전용 설명',file:true},
  linkScheme:'spinon-note',externalLinks:['https://example.org/private'],nativeModule:extension};

test('기본 모듈과 같은 이름의 확장을 별도 키로 등록하고 바인딩의 공개 범위를 고정한다',async t=>{
  const f=fixture(t);
  f.config(all);
  const response=f.create();
  assert.equal(response.ok,true);
  const files=['modules.d.mts','modules.mjs','native.d.mts','native.mjs'];
  assert.deepEqual(readdirSync(f.dir).sort(),files);
  for(const result of [JSON.stringify(response),...files.map(file=>readFileSync(join(f.dir,file),'utf8'))]){
    assert.doesNotMatch(result,/전용 구현|화면 전용 설명|client\.cpp|trial_7|api\.example|\/private|spinon-note/);
  }
  const {apiVersion,modules,getModule}=await f.read();
  assert.equal(apiVersion,'0.1.0');
  assert.deepEqual(Object.keys(modules),['storage','network','state','selection','camera','file','incoming','external','extension']);
  assert.ok(Object.isFrozen(modules));
  for(const [key,entry] of Object.entries(modules)){
    assert.equal(getModule(key,apiVersion),entry);
    assert.equal(entry.api,apiVersion);
    assert.ok(Object.isFrozen(entry)&&Object.isFrozen(entry.methods));
    assert.ok(entry.methods.length);
    for(const name of ['permission','invocation','failure','cancel','thread','lifetime','web','android','ios'])assert.ok(entry[name],name);
  }
  assert.equal(modules.camera.permission,'camera');
  assert.equal(modules.camera.invocation,'button');
  assert.equal(modules.camera.web,'unavailable');
  assert.equal(modules.extension.name,'camera');
  assert.equal(modules.extension.permission,'none');
  assert.deepEqual(modules.extension.methods,['format','clear']);
  assert.equal(modules.storage.cancel,'none');
  assert.equal(modules.network.cancel,'signal');
  assert.throws(()=>modules.extension.methods.push('extra'),TypeError);
  assert.throws(()=>getModule('storage','0.1.1'),{code:'VERSION'});
  for(const bad of ['toString','__proto__','constructor',null,['storage']]){
    assert.throws(()=>getModule(bad,apiVersion),{code:'UNAVAILABLE'});
  }
  assert.equal(f.create().error.code,'PROJECT');
});

test('설정이 없는 앱은 빈 표만 생성한다. 이전 확장 출력은 바뀌지 않는다',async t=>{
  const f=fixture(t);
  f.config({platformEvents:false});
  assert.equal(f.run('bindings','--out',f.dir).error.code,'PROJECT');
  assert.equal(f.create().ok,true);
  const {modules,getModule}=await f.read();
  assert.deepEqual(modules,{});
  assert.throws(()=>getModule('camera','0.1.0'),{code:'UNAVAILABLE'});
  assert.deepEqual(readdirSync(f.dir).sort(),['modules.d.mts','modules.mjs']);
  const old=join(f.root,'legacy');
  f.config({nativeModule:extension});
  assert.deepEqual(f.run('bindings','--out',old).data.files,['native.mjs','native.d.mts']);
  f.config({renderer:undefined});
  assert.equal(f.run('bindings','--modules','--out',old+'-doc').error.code,'PROJECT');
  assert.equal(f.run('bindings','--modules','--modules','--out',old+'-dup').error.code,'USAGE');
});

test('빌드 전에 프로젝트 설정과 구현 변경, 누락·변조·링크를 거부한다',t=>{
  const f=fixture(t);
  f.config(all);
  assert.equal(f.create().ok,true);
  const out=join(f.root,'app');
  const reject=(platform='android')=>{
    const result=f.run('build','--platform',platform,'--bindings',f.dir,'--out',out);
    assert.equal(result.error.code,'PROJECT');
    assert.ok(!existsSync(out));
  };
  for(const edit of [{storageId:'other'},{platformActions:{cameraReason:'다른 이유'}},
    {platformEvents:false},{networkOrigin:undefined},{nativeModule:{...extension,methods:['clear']}},
    {nativeModule:{...extension,permissions:['camera']}},{nativeModule:undefined}]){
    f.config({...all,...edit});
    reject();
  }
  f.config(all);
  f.save('client.cpp','// 변경된 소스');
  reject('ios');
  f.save('client.cpp','// 전용 구현');
  const name=join(f.dir,'modules.d.mts');
  const copy=join(f.root,'backup');
  renameSync(name,copy);
  reject('web');
  symlinkSync(copy,name);
  reject();
  rmSync(name);
  writeFileSync(name,'export {};');
  reject();
  assert.equal(readFileSync(name,'utf8'),'export {};');
});
