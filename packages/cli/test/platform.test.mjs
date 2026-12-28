import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync,rmSync,writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { projectInfo } from '../src/common.mjs';
import { compileFramework } from '../src/frameworks.mjs';
import { compile } from '../src/bundle.mjs';
import { nativeBuild } from '../src/native.mjs';

function sample(t) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-platform-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  return dir;
}

test('화면 상태 구독을 문서 앱에서 명시적으로 선택하고 OTA 미리보기와의 결합을 거부한다',t=>{
  const dir=sample(t);
  const config=opts=>{
    writeFileSync(join(dir,'spinon.json'),JSON.stringify({schemaVersion:1,entry:'App.jsx',...opts}));
    return projectInfo(dir);
  };
  writeFileSync(join(dir,'App.jsx'),'export default function App(){return <p>테스트</p>}');
  const renderer='document';
  for(const platformEvents of ['true',{},[],null,1]) {
    assert.throws(()=>config({renderer,platformEvents}),{code:'PROJECT'});
  }
  assert.throws(()=>config({platformEvents:true}),{code:'PROJECT'});
  assert.equal(config({renderer}).platformEvents,undefined);
  assert.equal(config({renderer,platformEvents:false}).platformEvents,undefined);
  assert.equal(config({renderer,platformEvents:true}).platformEvents,true);
  assert.throws(()=>nativeBuild('android','',dir,false,'',false,undefined,'{}',
    undefined,undefined,undefined,'{}',true),{code:'PROJECT'});
});

for (const bundler of ['vite','rspack']) {
  test(bundler+'의 세 렌더러에서 같은 화면 상태 패키지를 가져온다',async t=>{
    const dir=sample(t);
    for (const framework of ['vue','svelte']) {
      writeFileSync(join(dir,'App.'+framework),
        '<script'+(framework==='vue'?' setup':'')+'>\n'+
        'import {getPlatformState} from "@spinon/platform";\nconst value=getPlatformState().platform;\n</script>\n'+
        (framework==='vue'?'<template><p>{{value}}</p></template>':'<p>{value}</p>'));
      for (const target of ['web','ios']) {
        const result=await compileFramework(dir,target,'production',framework,bundler);
        assert.ok(result.code.includes('spinon.platform.state'));
      }
    }
    writeFileSync(join(dir,'App.jsx'),'import {getPlatformState} from "@spinon/platform";\n'+
      'export default function App(){return <p>{getPlatformState().platform}</p>}');
    for (const target of ['web','android']) {
      const result=await compile(dir,target,'production',bundler,false,'document');
      assert.ok(result.code.includes('spinon.platform.state'));
    }
  });
}

test('촉각과 권한은 문서 앱에서 기능별로 선언하며 OTA 앱에 추가하지 않는다',t=>{
  const dir=sample(t);
  const config=(platformActions,renderer)=>{
    writeFileSync(join(dir,'spinon.json'),JSON.stringify({schemaVersion:1,entry:'App.jsx',platformActions,renderer}));
    return projectInfo(dir);
  };
  writeFileSync(join(dir,'App.jsx'),'export default function App(){return <p>테스트</p>}');
  for(const value of [null,{},[],false,{selection:1},{file:false},{file:1},{selection:false},{photo:true},
    ...['','  ','a\0b','첫\n줄','\ud800',23,'한'.repeat(86)].map(cameraReason=>({cameraReason}))]) {
    assert.throws(()=>config(value,'document'),{code:'PROJECT'});
  }
  const cameraReason='사진 첨부';
  for (const value of [{file:true},{selection:true},{cameraReason},{selection:true,cameraReason}]) {
    assert.throws(()=>config(value),{code:'PROJECT'});
    assert.deepEqual(config(value,'document').platformActions,value);
    assert.throws(()=>nativeBuild('ios','',dir,false,'',false,undefined,'{}',
      undefined,undefined,undefined,'{}',false,undefined,value),{code:'PROJECT'});
  }
});
