import assert from 'node:assert/strict';
import { mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync } from 'node:fs';
import { SourceMap } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { compileFramework } from '../src/frameworks.mjs';
import { issueFile } from '../src/native.mjs';

for (const bundler of ['vite','rspack']) for (const framework of ['vue','svelte']) {
  test(bundler+' '+framework+' 하위 JS·스크립트·템플릿 구문 오류와 동명 파일 원본 맵',async t=>{
    const project=realpathSync(mkdtempSync(join(tmpdir(),'spinon-diagnostics-')));
    t.after(()=>rmSync(project,{recursive:true,force:true}));
    const put=(file,source)=>writeFileSync(join(project,file),source);
    const vue=framework==='vue';
    const open=vue?'<script setup>':'<script>';
    const wrap=text=>vue?'<template>\n'+text+'\n</template>':text;
    const first='other/Panel.'+framework;
    const second='card/Panel.'+framework;
    const render=path=>open+'\nimport Panel from "'+path+'"\n</script>\n'+wrap('<Panel/>');
    for (const dir of ['other','card']) mkdirSync(join(project,dir));
    put('App.'+framework,render('./'+first));
    put(first,render('../'+second));
    const build=(platform='android')=>compileFramework(project,platform,'development',framework,bundler);
    const panel=(code,view='<p>제목</p>')=>put(second,open+'\n// 한글\n'+code+'\n</script>\n'+wrap(view));
    const fails=(file,line,column)=>assert.rejects(build(),error=>{
      assert.equal(error.code,'BUILD');
      assert.deepEqual([error.details.file,error.details.line,error.details.column],[file,line,column]);
      return true;
    });
    panel('const what = ;');
    await fails(second,3,14);
    panel('const label=42',vue?'<p>{{ label + }}</p>':'<p>{label + }</p>');
    if (vue) await fails(second,6,7);
    else await fails(second,5,13);
    panel("import './label.js'");
    put('card/label.js','// aa\n// bb\nexport const label = ;');
    await fails('card/label.js',3,22);
    panel('throw new Error("확인")');
    for (const platform of ['android','web']) {
      const {code,map}=await build(platform);
      const data=JSON.parse(map);
      assert.ok(data.sources.includes(first));
      assert.ok(data.sources.includes(second));
      const lines=code.split('\n');
      const line=lines.findIndex(row=>/throw new Error\(['"]확인['"]\)/.test(row));
      assert.ok(line>=0);
      const loc=new SourceMap(data).findEntry(line,lines[line].indexOf('new Error'));
      assert.equal(loc.originalSource,second);
      assert.equal(loc.originalLine,2);
    }
  });
}

test('오류 표시에 검증한 마지막 파일 이름만 사용한다',()=>{
  assert.equal(issueFile('BUILD','카드/행.svelte'),'행.svelte');
  for (const file of [undefined, '/x.jsx','./x.jsx','x//x.jsx','x/../x.vue','x\u202e/x.tsx',
    'x:2/x.js','a\\b/x.vue','x.js?raw','a'.repeat(240)+'/x.ts']) {
    assert.equal(issueFile('RUNTIME',file),null);
  }
});
