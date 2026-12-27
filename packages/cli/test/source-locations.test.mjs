import assert from 'node:assert/strict';
import test from 'node:test';
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { SourceMap } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { compile } from '../src/bundle.mjs';
import { devCompiler } from '../src/refresh.mjs';
import { hostBoundary } from '../src/boundary.mjs';
import { parseDocumentTree, parseWebTree } from '../src/tree.mjs';
import { publish, query } from '../src/session.mjs';

function project(t) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'spinon-source-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return root;
}

test('출처는 프로젝트 내부의 이름이 확인된 시작 태그에만 할당한다', t => {
  const root = project(t);
  const locations = new Map();
  const inspect = hostBoundary(root,'android',false,locations).plugin.transform;
  for (const path of ['../File.jsx', 'node_modules/tool/File.jsx', 'a:b.jsx', 'a\nb.jsx', 'a?b.jsx']) {
    assert.equal(inspect('const view = <button/>;',join(root,path)), undefined);
  }
  const original = 'const view = <Panel><b/><img/><p data-spinon-source="1"/></Panel>;';
  const result = inspect(original,join(root,'한글 예제.tsx'));
  assert.equal(locations.size,1);
  const [[key, location]] = locations;
  assert.deepEqual(location,{tag:'img',file:'한글 예제.tsx',line:1,column:original.indexOf('<img')+1});
  assert.ok(result.code.includes('<img data-spinon-source="'+key+'"/>'));
  assert.equal(JSON.parse(result.map.toString()).sourcesContent[0], original);
});

for (const bundler of ['vite','rspack']) {
  test(bundler+'의 원본 열과 내장 소스는 JSX 변환 뒤에도 보존되며 일반 번들은 표식이 없다',async t=>{
    const dir = project(t);
    const code = [
      'export default function App() {',
      '  const props = { disabled: true };',
      '  return <div>🌱 한글 <button {...props} onClick={() => console.info("hello")}>ok</button></div>;',
      '}',
    ].join('\n');
    writeFileSync(join(dir,'App.jsx'),code);
    for (const platform of ['web','ios']) {
      const result = await devCompiler(compile, dir, platform, bundler, 'document')();
      assert.deepEqual([...result.locations.values()],['div','button'].map(tag=>({
        tag, file:'App.jsx', line:3, column:code.split('\n')[2].indexOf('<'+tag)+1,
      })));
      const map = JSON.parse(result.map);
      assert.equal(map.sourcesContent[map.sources.indexOf('App.jsx')],code);
      assert.ok(!result.map.includes(dir));
      const lines = result.code.split('\n');
      const n = lines.findIndex(line => line.includes('console.info("hello")'));
      assert.ok(n > 0);
      const entry = new SourceMap(map).findEntry(n, lines[n].indexOf('console.info("hello")'));
      assert.equal(entry.originalSource,'App.jsx');
      assert.equal(entry.originalLine,2);
      assert.equal(entry.originalColumn,code.split('\n')[2].indexOf('console.info'));
      for (const mode of ['development','production']) {
        const regular = await compile(dir,platform,mode,bundler,false,'document');
        assert.equal(regular.locations,undefined);
        assert.ok(!regular.code.includes('data-spinon-source'));
      }
    }
  });
}

test('숫자 표식의 범위와 태그, 세대를 대조하고 사용자 값과 키가 조회 결과나 로그에 남지 않는다', t=>{
  const dir = project(t);
  const nodes = key => [[1,0,'main',false,null],[2,1,'input',false,null,key]];
  const web = key => parseWebTree([1,[400,800],[0,0],nodes(key)]);
  const native = key => parseDocumentTree(JSON.stringify([42,1,3,[1,1,2,[400,800],[0,0],nodes(key)]]),'42');
  for (const key of [0, -1, 2**48, 1.5, 'secret', null]) {
    assert.equal(web(key), null);
    assert.equal(native(key), null);
  }
  let session;
  const dev = publish({platform:'ios',id:'test'},'preview',event=>{session=event.session;},dir);
  t.after(()=>dev.close());
  const report = {buildMs:2, files:[{bytes:20, sha256:'abc'}]};
  const source = {file:'App.jsx',line:3,column:7};
  const inspect = () => query('inspect',{session}).nodes[1];
  dev.build(report,new Map([[5,{...source,tag:'input'}]]));
  dev.document(native(5));
  assert.deepEqual(inspect().location,source);
  assert.ok(!Object.hasOwn(inspect(),'sourceKey'));
  dev.document(web(7));
  assert.equal(inspect().location,undefined);
  dev.build(report,new Map([[5,{...source,tag:'button'}]]));
  dev.document(web(5));
  assert.equal(inspect().location,undefined);
  dev.build(report);
  dev.document(native(5));
  assert.equal(inspect().location,undefined);
  assert.doesNotMatch(JSON.stringify(query('logs',{session})),/sourceKey|App\.jsx/);
});
