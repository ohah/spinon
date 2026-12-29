import assert from 'node:assert/strict';
import {mkdirSync, mkdtempSync, realpathSync, rmSync} from 'node:fs';
import {SourceMap} from 'node:module';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {root} from '../src/common.mjs';
import {panel} from '../scripts/vue-order/input.mjs';
import {setup} from '../scripts/vue-order/layout.mjs';

test('Vue 런타임의 실제 경로가 달라도 코드와 원본 위치, 모듈과 진단이 같다',async t=>{
  const base=realpathSync(mkdtempSync(join(tmpdir(),'spinon-vue-order-')));
  t.after(()=>rmSync(base,{recursive:true,force:true}));
  const {build,write}=await setup(base,root);
  let initial;
  for(const platform of ['web','android','ios'])for(const mode of ['development','production']){
    const a=await build('a',platform,mode);
    const z=await build('z',platform,mode);
    const label=platform+' '+mode;
    assert.deepEqual(z.report.files,a.report.files,label);
    assert.equal(z.html,a.html);
    assert.deepEqual(z.report.modules,a.report.modules);
    assert.deepEqual(z.report.diagnostics,a.report.diagnostics);
    for(const result of [a,z]){
      assert.ok(!result.map.includes(base)&&!result.code.includes(base));
      const map=JSON.parse(result.map);
      assert.ok(map.sources.includes('App.vue'));
      assert.ok(map.sources.map(decodeURIComponent).includes('부분/Panel.vue'));
      assert.ok(map.sources.some(name=>name.includes('vendor/@vue/runtime-core/')));
      const lines=result.code.split('\n');
      const line=lines.findIndex(value=>value.includes('선택 원본'));
      assert.ok(line>=0);
      const location=new SourceMap(map).findEntry(line,lines[line].indexOf('선택 원본'));
      assert.equal(decodeURIComponent(location.originalSource),'부분/value.js');
      assert.equal(location.originalLine,0);
    }
    if(platform==='web'&&mode==='production')initial=a.report.files;
  }
  write('부분/value.js',"export const label = '선택 변경';\n");
  const changed=await build('a','web','production');
  assert.notEqual(changed.report.files[0].sha256,initial[0].sha256);
  assert.ok(changed.code.includes('선택 변경'));
  assert.deepEqual((await build('z','web','production')).report.files,changed.report.files);
  // 파일 이름이 같은 두 하위 컴포넌트를 합치면 두 번째 표식과 원본 위치를 잃는다.
  mkdirSync(join(base,'화면 구성','기타'));
  write('기타/Panel.vue',`<script setup>
const second = '다른 항목';
</script>
<template><p>{{ second }}</p></template>`);
  write('App.vue',`<script setup>
import First from './부분/Panel.vue';
import Second from './기타/Panel.vue';
</script>
<template><div><First /><Second /></div></template>`);
  const pair=await build('a','android','development');
  assert.deepEqual((await build('z','android','development')).report.files,pair.report.files);
  assert.ok(pair.code.includes('선택 변경')&&pair.code.includes('다른 항목'));
  const names=JSON.parse(pair.map).sources.map(decodeURIComponent);
  for(const source of ['부분/Panel.vue','기타/Panel.vue']){
    assert.equal(names.filter(s=>s===source).length,1);
    assert.ok(pair.report.modules.includes(source));
  }
  write('부분/Panel.vue',panel.replace('ref(label)','ref(;'));
  for(const key of ['a','z']){
    await assert.rejects(build(key,'android','development'),error=>
      error.code==='BUILD'&&error.details?.file==='부분/Panel.vue'&&error.details.line===4);
  }
});
