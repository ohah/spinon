import assert from 'node:assert/strict';
import test from 'node:test';
import { createContext, runInContext } from 'node:vm';
import { cpSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { SourceMap } from 'node:module';
import { compile } from '../src/bundle.mjs';
import { components, devCompiler, signature } from '../src/refresh.mjs';

function app(label, add = 1) {
  return `import { useState, useLayoutEffect } from 'react';
export default function App() {
  const [value, setValue] = useState(0);
  useLayoutEffect(() => {
    globalThis.actions.push('open ${label}');
    return () => globalThis.actions.push('close ${label}');
  }, []);
  return <button onClick={() => setValue(v => v + ${add})}>${label} {value}</button>;
}`;
}

function preview() {
  let id = 10;
  const batches = [];
  const ctx = {
    actions: [], console, setTimeout, clearTimeout, performance,
    spinon: {
      onEvent(event) { ctx.event = event; },
      __internal: {
        claimRenderer() {
          return ops => {
            batches.push(ops);
            return { documentRevision: batches.length, renderTreeRevision: batches.length };
          };
        },
        readDocument(kind, owner) {
          if (kind === 1) return { text: ['', 'html', 'body', 'main'][owner] };
          if (kind === 3) return { value: owner === 3 ? 0 : 1 };
          if (kind === 4) return { value: owner + 1 };
          if (kind === 7) return { text: 'app' };
          if (kind === 8) return { value: ++id };
          throw Error('잘못된 조회');
        },
      },
    },
  };
  return { context: createContext(ctx), batches };
}

test('호환되는 훅만 수락하고 훅 순서·초기값·모듈 부작용이 바뀌면 다시 시작한다', () => {
  const source = app('초기');
  assert.ok(signature(source));
  assert.equal(signature(source), signature(app('변경', 3)));
  for (const variant of [
    source.replace('useState(0)', 'useState(1)'),
    source.replace('value, setValue', 'count, setValue'),
    source.replace('useLayoutEffect(()', 'useState(2); useLayoutEffect(()'),
    source.replace('useLayoutEffect(()', 'if (value) useLayoutEffect(()'),
    source.replace('useState(0)', 'useCustom(0)'),
    'alert();' + source,
    "import './other';" + source,
    source.replace('App()', 'Other()'),
    source.replace('const [value', 'const other = useState; const [value').replace('useState(0)', 'other(0)'),
    source.slice(2),
  ]) assert.notEqual(signature(variant), signature(source));
});

for (const bundler of ['vite', 'rspack']) {
  test(bundler + ' 교체 모듈은 기존 React 루트와 상태를 유지하고 이전 효과를 정리한다', async t => {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), 'spinon-hmr-')));
    t.after(() => rmSync(dir, { recursive: true, force: true }));
    const write = source => writeFileSync(join(dir, 'App.jsx'), source);
    const build = devCompiler(compile, dir, 'android', bundler, 'document');
    write(app('first'));
    const cold = await build();
    const { context, batches } = preview();
    assert.ok(cold.refresh);
    runInContext(cold.code, context);
    context.event(11);
    const before = context.__spinonRefresh.react;
    write(app('second', 3));
    const update = await build();
    assert.equal(update.refresh.key, cold.refresh.key);
    runInContext(update.refresh.patch, context);
    assert.equal(context.__spinonRefresh.react, before);
    assert.deepEqual(context.actions, ['open first', 'close first', 'open second']);
    assert.equal(context.__spinonRefresh.version, 2);
    context.event(11);
    assert.match(JSON.stringify(batches.at(-1)), /"4"/);
    const lines = update.refresh.patch.split('\n');
    const line = lines.findIndex(s => s.includes('open second'));
    assert.ok(line > 0);
    assert.equal(update.code.split('\n')[line], lines[line]);
    const original = new SourceMap(JSON.parse(update.map)).findEntry(line, lines[line].indexOf('open second'));
    assert.equal(original.originalSource, 'App.jsx');
    assert.equal(original.originalLine, 4);
    write(app('bad').replace('return <button', 'if (value) throw Error("교체 실패"); return <button'));
    const broken = await build();
    assert.throws(() => runInContext(broken.refresh.patch, context));
    const fresh = preview();
    runInContext(broken.code, fresh.context);
    assert.equal(fresh.context.__spinonRefresh.version, 1);
    for (const mode of ['development', 'production']) {
      const plain = await compile(dir, 'android', mode, bundler, false, 'document');
      assert.ok(!plain.code.includes('__spinonRefresh'));
    }
  });
}

test('교체 중의 실패는 새 앱의 실행 실패와 구분하고 이후 처리기 오류의 위치를 전달한다', async () => {
  const { observeRuntime } = await import('../src/runtime.mjs');
  const packets = [];
  const refresh = { pending: true, failed: false };
  const browser = createContext({
    location: { origin: 'http://localhost' }, refresh,
    addEventListener(_, callback) { browser.callback = callback; },
    fetch(_, data) { packets.push(data.headers['X-Spinon-Diagnostic']); },
  });
  runInContext('(' + observeRuntime.toString() + ')("/frame",refresh)', browser);
  const error = { filename: 'http://localhost/app.js', lineno: 7, colno: 9 };
  browser.callback(error);
  assert.equal(refresh.failed, true);
  refresh.pending = false;
  browser.callback({ ...error, filename: error.filename + '?refresh=4' });
  browser.callback({ ...error, filename: 'http://elsewhere/app.js' });
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(packets, ['exception 0 7 9']);
});

function example(t, name = 'components') {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'spinon-components-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const dir = join(root, 'app');
  cpSync(new URL('../examples/' + name + '/', import.meta.url), dir, { recursive: true });
  return dir;
}

test('컴포넌트 경로를 한 번만 방문하며 순환·별칭·루트 이탈·부작용에는 일반 빌드를 선택한다', t => {
  const dir = example(t);
  const file = join(dir, 'parts/Counter.tsx');
  const original = readFileSync(file, 'utf8');
  const label = join(dir, 'parts/Label.jsx');
  const source = readFileSync(label, 'utf8');
  const previous = components(dir);
  assert.equal(previous.sources.size, 3);
  writeFileSync(file, "import Second from './Label.jsx';\n" + original);
  assert.equal(components(dir).sources.size, 3);
  writeFileSync(file, original);
  writeFileSync(label, "import App from '../App.jsx';\n" + source);
  assert.equal(components(dir), null);
  writeFileSync(label, 'globalThis.hit = true;\n' + source);
  assert.equal(components(dir), null);
  writeFileSync(label, source);
  writeFileSync(join(dir, '../Outside.jsx'),source);
  symlinkSync(label, join(dir, 'parts/Alias.jsx'));
  for (const path of ['./Alias.jsx', '../../Outside.jsx', './Missing.jsx', './Label']) {
    writeFileSync(file, original.replace('./Label.jsx',path));
    assert.equal(components(dir), null, path);
  }
  writeFileSync(file, original.replace('useState(0)', 'useState(5)'));
  assert.notEqual(components(dir).key, previous.key);
});

for (const bundler of ['vite', 'rspack']) {
  test(bundler + ' JSX·TSX 계층에서 두 상태와 파일 위치를 보존하고 입력이 어긋나면 일반 빌드로 복구한다', async t => {
    const dir = example(t);
    const build = devCompiler(compile, dir, 'ios', bundler, 'document');
    const { context, batches } = preview();
    const initial = await build();
    runInContext(initial.code, context);
    const id = name => batches[0].find(op => op.type === 'createElement' && op.name === name).id;
    context.event(id('input'), '97531');
    context.event(id('button'));
    const file = join(dir, 'parts/Counter.tsx');
    const original = readFileSync(file, 'utf8');
    writeFileSync(file, original.replace('>Add<','>Step<').replace('n + 1','n + 3'));
    const update = await build();
    assert.equal(initial.refresh.key, update.refresh.key);
    const lines = update.refresh.patch.split('\n');
    const line = lines.findIndex(s => s.includes('Step'));
    assert.ok(line >= 0);
    const pos = new SourceMap(JSON.parse(update.map)).findEntry(line, lines[line].indexOf('Step'));
    assert.equal(pos.originalSource, 'parts/Counter.tsx');
    assert.equal(pos.originalLine, 7);
    runInContext(update.refresh.patch, context);
    assert.deepEqual(Array.from(batches.at(-1), op => op.data), ['Step']);
    context.event(id('button'));
    assert.deepEqual(Array.from(batches.at(-1), op => op.data), ['4']);
    const changed = async (...args) => {
      if (args.at(-1)?.key) writeFileSync(file, original);
      return compile(...args);
    };
    const fallback = await devCompiler(changed, dir, 'ios', bundler, 'document')();
    assert.ok(!fallback.refresh);
    assert.ok(!fallback.code.includes('__spinonRefresh'));
  });
}

test('중첩한 훅은 별도 컴포넌트로 등록하지 않고 사용처에 상태 변경을 전파한다', t => {
  const dir = example(t, 'hooks');
  const nested = join(dir, 'useStep.js');
  const outer = join(dir, 'useCount.ts');
  const child = readFileSync(nested, 'utf8');
  const parent = readFileSync(outer, 'utf8');
  const before = components(dir);
  assert.equal(before.sources.size, 3);
  assert.equal(before.aliases.size, 1);
  writeFileSync(nested, child.replace('size * 1', 'size * 3'));
  assert.equal(components(dir).entry, before.entry);
  writeFileSync(nested, child.replace('useState(0)', 'useState(10)'));
  assert.notEqual(components(dir).entry, before.entry);
  assert.notEqual(components(dir).key, before.key);
  for (const invalid of [
    child.replace('useStep()', 'useOther()'),
    child.replace('export default', 'export'),
    child.replace('const [count', 'if (false) useState(4); const [count'),
    child + '\nexport const extra = 0;',
    'console.log();\n' + child,
    "import { useCount } from './useCount.ts';\n" + child,
  ]) {
    writeFileSync(nested, invalid);
    assert.equal(components(dir), null);
  }
  writeFileSync(nested, child);
  for (const invalid of [parent.replaceAll('useStep','useAlias').replace('useAlias.js','useStep.js'),
    parent.replace('useStep();', 'useUnknown();'), parent.replace('useStep();', 'useStep;')]) {
    writeFileSync(outer, invalid);
    assert.equal(components(dir), null);
  }
  writeFileSync(outer, parent);
  const main = join(dir, 'App.jsx');
  const app = readFileSync(main, 'utf8');
  writeFileSync(main, "import useStep from './useStep.js';\n" +
    app.replace('  return <div', '  const [shared] = useStep();\n  return <div'));
  const shared = components(dir);
  assert.equal(shared.sources.size, 3);
  assert.equal(shared.aliases.size, 1);
  writeFileSync(nested, child.replace('useState(0)', 'useState(5)'));
  assert.notEqual(components(dir).entry, shared.entry);
});

for (const bundler of ['vite', 'rspack']) {
  test(bundler + ' 안쪽 JS 훅과 바깥 TS 훅의 콜백을 교체하고 원본 위치를 보존한다', async t => {
    const dir = example(t, 'hooks');
    const build = devCompiler(compile, dir, 'android', bundler, 'document');
    const { context, batches } = preview();
    const cold = await build();
    runInContext(cold.code, context);
    const button = batches[0].find(op => op.type === 'createElement' && op.name === 'button').id;
    const click = expected => {
      context.event(button);
      assert.deepEqual(Array.from(batches.at(-1), op => op.data), [String(expected)]);
    };
    click(1);
    for (const [name, before, after, expected] of [
      ['useStep.js', 'size * 1', 'size * 3', 4],
      ['useCount.ts', 'number = 1', 'number = 2', 10],
    ]) {
      const file = join(dir, name);
      writeFileSync(file, readFileSync(file, 'utf8').replace(before, after));
      const update = await build();
      assert.equal(update.refresh.key, cold.refresh.key);
      runInContext(update.refresh.patch, context);
      click(expected);
      const map = JSON.parse(update.map);
      assert.equal(map.sourcesContent[map.sources.indexOf(name)], readFileSync(file, 'utf8'));
      const lines = update.refresh.patch.split('\n');
      const marker = name === 'useStep.js' ? 'size * 3' : 'step = 2';
      const index = lines.findIndex(line => line.includes(marker));
      assert.ok(index > 0);
      const pos = new SourceMap(map).findEntry(index, lines[index].indexOf(marker));
      assert.equal(pos.originalSource, name);
      assert.equal(pos.originalLine, 4);
    }
  });
}

for (const bundler of ['vite','rspack']) {
  test(bundler+' 로컬 모듈은 정리한 값으로 재평가한 후 이전 처리기로 수락한다',async t=>{
    const dir=example(t,'hot');
    const file=join(dir,'label.js');
    const source=readFileSync(file,'utf8');
    const build=devCompiler(compile,dir,'android',bundler,'document');
    const cold=await build();
    const {context,batches}=preview();
    assert.ok(cold.refresh);
    runInContext(cold.code,context);
    const data=context.__spinonRefresh.module('label.js').data;
    const show=context.showLabel;
    for (const [next,want] of [['B','A→B A 수락'],['C','B→C B 수락']]) {
      writeFileSync(file,source.replace("'A'","'"+next+"'"));
      const changed=await build();
      assert.equal(changed.refresh.key,cold.refresh.key);
      runInContext(changed.refresh.patch,context);
      assert.equal(data,context.__spinonRefresh.module('label.js').data);
      assert.notEqual(show,context.showLabel);
      assert.ok(JSON.stringify(batches.at(-1)).includes(want));
      const lines=changed.refresh.patch.split('\n');
      const index=lines.findIndex(line=>line.includes('throw new Error') && line.includes('전체 리로드 검사'));
      assert.ok(index>=0);
      const position=new SourceMap(JSON.parse(changed.map)).findEntry(index,lines[index].indexOf('new Error'));
      assert.equal(position.originalSource,'label.js');
      assert.equal(position.originalLine,source.split('\n').findIndex(line=>line.includes('throw new Error')));
    }
    writeFileSync(file,source.replace("'A'","'D'"));
    const rejected=await build();
    assert.throws(()=>runInContext(rejected.refresh.patch,context),/전체 리로드 검사/);
    const reset=preview();
    runInContext(rejected.code,reset.context);
    assert.equal(reset.context.__spinonRefresh.version,1);
    assert.ok(JSON.stringify(reset.batches).includes('D 0'));
    writeFileSync(file,source.replaceAll('import.meta.hot','import.meta /* guard */ .hot'));
    for (const platform of ['web','android','ios']) {
      const production=await compile(dir,platform,'production',bundler,false,'document');
      assert.ok(!production.refresh);
      assert.doesNotMatch(production.code,/__spinonRefresh|전체 리로드 검사/);
      const graph=await compile(dir,platform,'production',bundler,true,'document');
      const files=Object.keys(graph.files).filter(k=>k.endsWith('.js'));
      assert.ok(files.length);
      for (const name of files) {
        assert.doesNotMatch(graph.files[name],/__spinonRefresh|전체 리로드 검사|import\.meta\.hot/);
      }
      assert.ok(files.some(name=>JSON.parse(graph.files[name+'.map']).sourcesContent.includes(readFileSync(file,'utf8'))));

    }
  });
}

test('자기 모듈 수락과 정리의 범위를 벗어나면 호환 교체를 시도하지 않는다', t=>{
  const dir=example(t,'hot');
  const file=join(dir,'label.js');
  const source=readFileSync(file,'utf8');
  const before=components(dir);
  assert.equal(before.hot.size,1);
  for (const body of [
    "import './other.js';\n"+source,
    "const globalThis = {};\n"+source,
    source+"\nimport('./other.js');",
    source+"\nawait 1;",
    source.replace('hot.dispose(saved','hot.dispose(async saved'),
    source.replace('hot.accept(next','hot.accept(async next'),
    source.replace('hot.accept(next',"hot.accept('./other.js', next"),
    source.replace('hot.dispose(saved','hot.accept(saved'),
    source.replace('if (import.meta.hot)','if (false)'),
    source.replace('import.meta.hot.data','import.meta.hot.invalidate()'),
    source.replace('export function label','export function wrong'),
    source+"\nimport.meta.hot.dispose(()=>{});",
  ]) {
    writeFileSync(file,body);
    assert.equal(components(dir),null,body);
  }
  writeFileSync(file,source+'\nexport const extra=1;');
  assert.notEqual(components(dir).key,before.key);
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 두 컴포넌트가 공유하는 TS 모듈의 한 번 정리, 예외와 비동기 결과 거절',async t=>{
    const dir=example(t,'hot');
    const file=join(dir,'label.ts');
    const source=readFileSync(join(dir,'label.js'),'utf8').replace('label(count)','label(count:number)');
    const entry=readFileSync(join(dir,'App.jsx'),'utf8').replace('label.js','label.ts')
      .replace('<p>모듈 교체</p>','<Title/>');
    writeFileSync(join(dir,'App.jsx'),"import Title from './Title.jsx';\n"+entry);
    writeFileSync(join(dir,'Title.jsx'),"import {label} from './label.ts';export default function Title(){return <p>{label(10)}</p>}");
    const build=devCompiler(compile,dir,'ios',bundler,'document');
    for (const [cleanup,error] of [['',''],["throw new Error('cleanup');",'cleanup'],['return Promise.resolve();','비동기']]) {
      const {context}=preview();
      writeFileSync(file,source.replace('delete globalThis.showLabel;', "globalThis.actions.push('close');"+cleanup));
      assert.equal(components(dir).hot.size,1);
      const first=await build();
      assert.ok(first.refresh);
      runInContext(first.code,context);
      writeFileSync(file,source.replace("'A'","'B'"));
      const changed=await build();
      assert.equal(changed.refresh.key,first.refresh.key);
      if (error) assert.throws(()=>runInContext(changed.refresh.patch,context),new RegExp(error));
      else runInContext(changed.refresh.patch,context);
      assert.equal(context.__spinonRefresh.version,error?1:2);
      assert.deepEqual(context.actions,['close']);
    }
  });
}
