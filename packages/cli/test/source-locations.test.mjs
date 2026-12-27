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

test('React에서 직접 가져온 함수의 호출만 표시하고 중첩 인자와 실행 순서를 보존한다', t=>{
  const root = project(t);
  const locations = new Map();
  const inspect = hostBoundary(root,'android',false,locations).plugin.transform;
  const start = "import * as R from 'react'; import {createElement as h} from 'react';\n";
  const code = start + [
    "const text = '🌿'; return R.createElement('div', null,",
    "  h('button', { /* 앞 */ title: run(1), 'aria-label': run(2), }, text),",
    "  h('img', /* 설명 */), h('p', {}, h('span', null, run(3))));",
  ].join('\n');
  const original = code.replace('const text','export function view(run) { const text')+' }';
  const transformed = inspect(original,join(root,'View.js'));
  assert.deepEqual([...locations.values()].map(l=>l.tag),['div','button','img','p','span']);
  const calls = [];
  function h(tag, props, ...children) {
    const {['data-spinon-source']:id, ...rest} = props;
    assert.equal(locations.get(Number(id)).tag,tag);
    return [tag,rest,...children];
  }
  const show = new Function('R','h',transformed.code.slice(start.length).replace('export ','')+'; return view;');
  const result = show({createElement:h},h)(n=>{calls.push(n);return n;});
  assert.deepEqual(calls,[1,2,3]);
  assert.deepEqual(result,['div',{},['button',{title:1,'aria-label':2},'🌿'],['img',{}],['p',{},['span',{},3]]]);
});

test('다른 바인딩이나 불명확한 속성의 호출에는 표식을 추가하지 않는다',t=>{
  const root = project(t);
  const locations = new Map();
  const inspect = hostBoundary(root,'ios',false,locations).plugin.transform;
  const cases = [
    "import React from 'other'; React.createElement('a',{});",
    "import type React from 'react'; React.createElement('a',{});",
    "import {type createElement as h} from 'react'; h('p',{});",
    "import {cloneElement as h} from 'react'; h('p',{});",
    "React.createElement('span',{}); createElement('img',{});",
    "import * as React from 'react'; function f(React){return React.createElement('button',{});}",
    "import {createElement as h} from 'react'; { const h = obj; h('p',{}); }",
    "import {createElement as h} from 'react'; h = f; h('div',{});",
    "import R from 'react'; R.createElement=other; R.createElement('div',{});",
    "import R from 'react'; delete R[key]; R.createElement('div',{});",
    "import R from 'react'; R['createElement']('div',{});",
    ...["tag,{}", "'svg',{}", "'p',props", "'p',{...rest}", "'p',{[key]:1}",
        "'p',{'data-spinon-source':3}", "'div',undefined", "'div',...args"]
      .map(args=>"import {createElement as h} from 'react'; h("+args+");"),
  ];
  for (const code of cases) assert.equal(inspect(code,join(root,'other.ts')),undefined,code);
  assert.equal(locations.size,0);
});

for (const bundler of ['vite','rspack']) {
  test(bundler+'의 JS·TS React 호출 위치와 소스맵이 원문을 가리킨다',async t=>{
    const dir = project(t);
    const view = "import R from 'react';\nimport Label from './Label.ts';\n"+
      "export default function View(){ const name='🌱'; return R.createElement('button',{onClick:()=>console.info(12345)},R.createElement(Label,null)); }";
    const label = "import {createElement as make} from 'react';\nexport default function Label(){ return make('span',null,'Hello'); }";
    writeFileSync(join(dir,'App.jsx'),"import View from './View.js'; export default function App(){return <View/>;}");
    writeFileSync(join(dir,'View.js'),view);
    writeFileSync(join(dir,'Label.ts'),label);
    const result = await devCompiler(compile, dir, 'android', bundler, 'document')();
    assert.equal(result.locations.size,2);
    const map = JSON.parse(result.map);
    for (const [tag,file,source,line,start] of [['button','View.js',view,3,'R.createElement'],['span','Label.ts',label,2,'make(']]) {
      const column = source.split('\n')[line-1].indexOf(start)+1;
      assert.deepEqual([...result.locations.values()].find(l=>l.tag===tag),{tag,file,line,column});
      assert.equal(map.sourcesContent[map.sources.indexOf(file)],source);
    }
    const lines = result.code.split('\n');
    const n = lines.findIndex(line=>line.includes('console.info(12345)'));
    assert.ok(n>=0);
    const entry = new SourceMap(map).findEntry(n,lines[n].indexOf('console.info(12345)'));
    assert.equal(entry.originalSource,'View.js');
    assert.equal(entry.originalLine,2);
    assert.equal(entry.originalColumn,view.split('\n')[2].indexOf('console.info'));
    const regular = await compile(dir,'android','production',bundler,false,'document');
    assert.equal(regular.locations,undefined);
    assert.ok(!regular.code.includes('data-spinon-source'));
  });
}
