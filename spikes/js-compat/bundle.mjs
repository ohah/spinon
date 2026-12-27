import { build } from 'vite';
import { parse } from 'acorn';
import { analyze } from 'eslint-scope';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { relative } from 'node:path';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('.', import.meta.url));

export function globals(code) {
  const ast = parse(code, { ecmaVersion: 'latest', ranges: true });
  const { globalScope } = analyze(ast, { ecmaVersion: 2024, sourceType: 'script' });
  return [...new Set(globalScope.through.map(ref => ref.identifier.name))].sort();
}

export async function bundle(entry, mode = 'production') {
  assert.ok(mode === 'development' || mode === 'production', '지원하지 않는 빌드 모드');
  const result = await build({
    root, configFile: false, envFile: false, logLevel: 'error', mode,
    oxc: { jsx: { runtime: 'automatic' } },
    define: { 'process.env.NODE_ENV': JSON.stringify(mode) },
    build: {
      write: false, target: 'es2022', minify: false, sourcemap: false,
      lib: { entry: root + entry, formats: ['iife'], name: 'Probe' },
    },
  });
  const outputs = [result].flat().flatMap(group => group.output);
  assert.equal(outputs.length, 1);
  const [chunk] = outputs;
  assert.equal(chunk.type, 'chunk');
  assert.deepEqual([...chunk.imports, ...chunk.dynamicImports], []);
  const modules = chunk.moduleIds.map(id => id.startsWith(root) ? relative(root, id) : id).sort();
  const code = chunk.code;
  const names = globals(code);
  const sha256 = createHash('sha256').update(code).digest('hex');
  return { code, report: { sha256, modules, globals: names } };
}

export async function artifacts() {
  const chunks = {};
  for (const [key, entry] of Object.entries({
    mobile: 'mobile.jsx', scheduling: 'scheduling.js', web: 'web.jsx',
  })) {
    const chunk = await bundle(entry);
    const { modules, globals } = chunk.report;
    assert.ok(modules.includes('node_modules/scheduler/cjs/scheduler.production.js'));
    assert.equal(modules.some(id => id.endsWith('.development.js')), false);
    assert.equal(modules.some(id => id.includes('react-dom/')), key === 'web');
    assert.equal(modules.some(id => id.includes('react-reconciler/')), key === 'mobile');
    assert.equal(globals.includes('document'), key === 'web');
    assert.equal(globals.some(name => ['require', 'module', 'Buffer', 'fetch', 'Worker'].includes(name)), false);
    chunks[key] = chunk;
  }
  return chunks;
}
