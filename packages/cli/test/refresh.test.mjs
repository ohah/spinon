import assert from 'node:assert/strict';
import test from 'node:test';
import { createContext, runInContext } from 'node:vm';
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { SourceMap } from 'node:module';
import { compile } from '../src/bundle.mjs';
import { devCompiler, signature } from '../src/refresh.mjs';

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
