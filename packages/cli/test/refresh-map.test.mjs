import {test} from 'node:test';
import assert from 'node:assert/strict';
import {cpSync,mkdtempSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {compile,nameFor} from '../src/bundle.mjs';
import {devCompiler} from '../src/refresh.mjs';

const example=fileURLToPath(new URL('../examples/hot/',import.meta.url));
const adapters=['spinon/refresh/react.cjs','spinon/refresh/jsx.cjs','spinon/refresh/runtime.mjs'];

for(const bundler of ['vite','rspack']) for(const platform of ['web','android','ios']){
  test(bundler+' '+platform+'에서 프로젝트 위치를 바꿔도 교체 도우미 경로가 같다',async t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-location-'));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    const copy=join(root,'두 번째','app');
    cpSync(example,copy,{recursive:true});
    const build=dir=>devCompiler(compile,dir,platform,bundler,'document')();
    const initial=await build(example),next=await build(copy);
    assert.ok(initial.refresh && next.refresh);
    assert.deepEqual(next.report.files,initial.report.files);
    if(bundler==='rspack') {
      // 같은 경로에서 상위 package.json의 종류만 바꾸는 대조군이다.
      for(const type of ['module','commonjs']) {
        writeFileSync(join(root,'package.json'),JSON.stringify({type}));
        const variant=await build(copy);
        assert.deepEqual(variant.report.files,initial.report.files);
        assert.deepEqual(variant.report.modules.toSorted(),initial.report.modules.toSorted());
      }
    }
    assert.deepEqual(next.report.modules.toSorted(),initial.report.modules.toSorted());
    for(const name of adapters)assert.ok(next.report.modules.includes(name),name);
    const {sources,sourcesContent}=JSON.parse(next.map);
    for(const name of [...adapters.slice(0,2),'App.jsx','label.js']){
      assert.ok(sources.includes(name),name);
      assert.ok(sourcesContent[sources.indexOf(name)]?.length);
    }
    for(const user of ['react.cjs','jsx.cjs','runtime.mjs']) {
      const path='src/refresh/'+user;
      assert.equal(nameFor(join(copy,path),copy),path);
    }
  });
}
