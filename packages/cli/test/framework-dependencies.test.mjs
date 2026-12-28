import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { compile } from '../src/bundle.mjs';
import { inspectDependencies } from '../scripts/framework-dependencies.mjs';

test('출석 예제의 패키지와 매핑된 원본을 개별 확인한다',async ()=>{
  const app=fileURLToPath(new URL('../examples/record',import.meta.url));
  const {report,map:raw}=await compile(app,'android','production','vite',false,'document');
  const map=JSON.parse(raw);
  const audit=(reportChange={},mapChange={})=>inspectDependencies('react',{...report,...reportChange},{...map,...mapChange});
  const result=audit();
  assert.deepEqual(result.libraries.map(l=>[l.name,l.version]),[
    ['react','19.2.8'],['react-reconciler','0.33.0'],['scheduler','0.27.0'],
  ]);
  assert.ok(result.libraries[1].uses.includes('scheduler'));
  const modules=report.modules;
  for (const extra of ['vendor/vue/index.js','vendor/react/../package.json',modules[0]]) {
    assert.throws(()=>audit({modules:[...modules,extra]}),assert.AssertionError);
  }
  assert.throws(()=>audit({modules:modules.filter(p=>!p.includes('scheduler'))}),assert.AssertionError);
  assert.throws(()=>audit({platform:'web'}),assert.AssertionError);
  const sourcesContent=[...map.sourcesContent];
  sourcesContent[map.sources.indexOf('vendor/scheduler/index.js')]+=' ';
  assert.throws(()=>audit({},{sourcesContent}),assert.AssertionError);
});
