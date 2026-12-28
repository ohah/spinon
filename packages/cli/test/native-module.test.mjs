import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync,rmSync,writeFileSync,readFileSync,symlinkSync } from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {projectInfo} from '../src/common.mjs';
import {generateBindings,stageNativeModule} from '../src/native-module.mjs';

function sample(t) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-module-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const save=(name,value)=>writeFileSync(join(dir,name),value);
  save('App.jsx','export default function App(){return <p>테스트</p>}');
  const config={name:'notes',api:'0.1.0',methods:['a','b'],permissions:[],ios:'one.cpp',android:'two.cpp'};
  const write=(custom={},renderer='document')=>save('spinon.json',JSON.stringify(
    {schemaVersion:1,entry:'App.jsx',renderer,nativeModule:{...config,...custom}}));
  const read=(...args)=>{write(...args);return projectInfo(dir).nativeModule;};
  save('one.cpp','// 첫째');
  save('two.cpp','// 둘째');
  return {dir,read,save};
}

test('확장 모듈 등록 시 고정 API, 권한과 일반 파일을 확인한다',t=>{
  const {dir,read,save}=sample(t);
  assert.throws(()=>read({},'counter'),{code:'PROJECT'});
  symlinkSync('one.cpp',join(dir,'link.cpp'));
  for (const invalid of [{other:1},{permissions:['camera']},{api:1},{api:'0.1.1'},{name:'../a'},
    {name:'n"ote'},{methods:['a','a']},{methods:['a\n;']},{methods:[]},{methods:['a'.repeat(49)]},
    {methods:Array.from({length:33},(_,i)=>'n'+i)},{android:'../two.cpp'},{ios:'link.cpp'},
    {android:'App.jsx'},{ios:'no.cpp'},{android:null}]) {
    assert.throws(()=>read(invalid),{code:'PROJECT'});
  }
  for (const value of ['',new Uint8Array([255]),'a\0b','x'.repeat(262145)]) {
    save('one.cpp',value);
    assert.throws(()=>read(),{code:'PROJECT'});
  }
});

test('등록 정보나 어느 플랫폼의 소스가 바뀌어도 바인딩 ID가 달라진다',t=>{
  const {read,dir,save}=sample(t);
  const mod=read();
  assert.deepEqual(read(),mod);
  assert.notEqual(read({name:'other'}).id,mod.id);
  assert.notEqual(read({methods:['b']}).id,mod.id);
  save('one.cpp','// 변경');
  assert.notEqual(read().id,mod.id);
  save('one.cpp','// 첫째');
  save('two.cpp','// 교체');
  assert.notEqual(read().id,mod.id);
  const out=join(dir,'types');
  const current=generateBindings(out,mod);
  assert.throws(()=>generateBindings(out,mod),{code:'PROJECT'});
  for (const f of current.files) {
    const text=readFileSync(join(out,f),'utf8');
    assert.ok(text.includes(mod.id));
    assert.ok(!text.includes('첫째') && !text.includes('둘째'));
  }
  const path=stageNativeModule(dir,'android',mod);
  assert.equal(readFileSync(path,'utf8'),'// 둘째');
  const registry=readFileSync(join(dir,'extension_registry.h'),'utf8');
  assert.ok(registry.includes(mod.id) && registry.includes('method=="a" || method=="b"'));
});

test('추가 모듈이 있으면 권한 없는 OTA와 사전 빌드 앱에 연결하지 않는다',t=>{
  const {dir,read}=sample(t);
  read();
  const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
  const out=join(dir,'out');
  for (const args of [['graph','--app-id','notes','--runtime-id','native:1','--embed','--ota-preview','never.json','--out',out],
                      ['preview-serve']]) {
    assert.throws(()=>execFileSync(process.execPath,[cli,...args,'--project',dir,'--platform','ios','--json'],
      {stdio:'pipe'}),error=>JSON.parse(error.stdout).error.code===(args[0]==='graph'?'USAGE':'PROJECT'));
  }
});
