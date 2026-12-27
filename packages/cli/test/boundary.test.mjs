import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { compile } from '../src/bundle.mjs';
import { hostBoundary } from '../src/boundary.mjs';

const inspect = (code,platform='android',file='App.tsx')=>{
  const host = hostBoundary('/app',platform);
  host.plugin.transform(code,'/app/'+file);
  return host.result().diagnostics;
};

test('지역 이름, 속성, 타입, 문자열과 존재 검사를 전역 참조로 오인하지 않는다',()=>{
  const code = `
    import type {Stats} from 'node:fs';
    import {type Dirent} from 'fs';
    type A = Worker | typeof Buffer;
    const data = {Worker: 'window', Buffer: 0, fs: 'fs'};
    function probe(window: Window, require: Function, process: unknown) {
      const Buffer = 0, Worker = 1;
      return [window.open, data.Worker, data.fs, process, Worker, Buffer, require('node:fs')];
    }
    // navigator.serviceWorker window.open()
    const a = [typeof Worker, typeof globalThis.Buffer, typeof window, process.env.NODE_ENV];
    function Local({globalThis}) { return globalThis.window; }
  `;
  assert.deepEqual(inspect(code),[]);
  for (const path of ['node_modules/pkg/app.ts','../elsewhere.ts']) assert.deepEqual(inspect('window.open()', 'ios',path),[]);
});

test('브라우저 경계와 Node 전역, 접근 방법과 대상에 따라 위치를 구분한다',()=>{
  const code = `window.open(); location.href; history.back(); globalThis["Worker"];
new SharedWorker("w"); navigator?.serviceWorker; document.createElement("CANVAS"); <canvas/>;
new OffscreenCanvas(); navigator.gpu; new GPUDevice(); globalThis.navigator.serviceWorker;
Buffer.from([]); process.cwd(); globalThis.setImmediate(fn); fs.readFileSync();`;
  const unprovided=['Buffer','process','setImmediate','fs'];
  for (const p of ['android','ios','web']) {
    const actual = inspect(code,p);
    assert.deepEqual(actual.map(i=>i.api),p==='web' ? unprovided :
      ['window','location','history','Worker','SharedWorker','navigator.serviceWorker','canvas','canvas',
       'OffscreenCanvas','navigator.gpu','GPUDevice','navigator.serviceWorker',...unprovided]);
    assert.deepEqual(actual.at(-4),{file:'App.tsx',line:4,column:1,api:'Buffer',kind:'node-global'});
  }
  assert.equal(inspect('window;'.repeat(70)).length,64);
});

test('원본 TSX와 중첩 모듈을 검사하고 번들러의 변환 전 위치를 보존한다',async t=>{
  const root=mkdtempSync(join(tmpdir(),'spinon-boundary-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  mkdirSync(join(root,'src'));
  const app=join(root,'App.jsx'), other=join(root,'src','value.ts');
  writeFileSync(app,"import {n} from './src/value.ts'; export default function App(){return <button>{n}</button>}");
  const source='type A = Worker;\nexport const n: number = window.document ? 42 : 0;';
  writeFileSync(other,source);
  for (const mode of ['development','production']) for (const platform of ['web','ios','android']) {
    const {report}=await compile(root,platform,mode);
    assert.equal(report.execution,platform==='web' ? 'browser' : 'spinon-js-runtime');
    assert.deepEqual(report.diagnostics,platform==='web' ? [] :
      [{file:'src/value.ts',line:2,column:26,api:'window',kind:'browser-global'}]);
  }
  for (const [code,api] of [
    ["import fs from 'fs';",'fs'],["export * from 'node:fs/promises';",'node:fs/promises'],
    ["require('node:buffer');",'node:buffer'],["import('node:fs');",'node:fs'],
  ]) {
    writeFileSync(other,'\n'+code+'\nexport const n=1;');
    for (const p of ['web','android','ios']) await assert.rejects(compile(root,p,'production'),e=>{
      assert.equal(e.code,'BUILD');
      assert.deepEqual(e.details,{kind:'node-module',api,file:'src/value.ts',line:2,column:code.indexOf("'")+1});
      return true;
    });
  }
});
