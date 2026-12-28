import assert from 'node:assert/strict';
import test from 'node:test';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { networkOrigin, projectInfo } from '../src/common.mjs';

test('전송 출처는 정규 HTTPS 출처 또는 명시 포트가 있는 로컬 서버만 허용한다',()=>{
  assert.equal(networkOrigin(undefined),undefined);
  for (const value of ['https://example.org','https://example.org:8443','http://127.0.0.1:3000'])
    assert.equal(networkOrigin(value),value);
  for (const value of [null,0,'','http://example.org','https://example.org/','https://u@example.org',
    'https://example.org?q','https://example.org:443','https://EXAMPLE.org','https://example.org#',
    'http://127.0.0.1:0','http://127.0.0.1','http://localhost:8080','http://127.0.0.2:8080']) {
    assert.throws(()=>networkOrigin(value),{code:'PROJECT'});
  }
});

test('명시적 문서 앱에서만 전송 호스트를 선택하고 기본 프로젝트에는 남기지 않는다',t=>{
  const dir=mkdtempSync(join(tmpdir(),'spinon-origin-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const networkOrigin='https://example.org';
  function read(extra) {
    writeFileSync(join(dir,'spinon.json'),JSON.stringify({schemaVersion:1,entry:'App.jsx',...extra}));
    return projectInfo(dir);
  }
  for (const entry of ['App.jsx','App.vue','App.svelte']) writeFileSync(join(dir,entry),'');
  assert.throws(()=>read({networkOrigin}),{code:'PROJECT'});
  for (const options of [{},{framework:'vue',entry:'App.vue'},{framework:'svelte',entry:'App.svelte'}]) {
    assert.equal(read({...options,renderer:'document',networkOrigin}).origin,networkOrigin);
    assert.equal(read({...options,renderer:'document'}).origin,undefined);
  }
});
