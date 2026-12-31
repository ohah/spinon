import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { createContext, runInContext } from 'node:vm';
import { artifacts } from './bundle.mjs';
import { samples, verify } from './cases.mjs';

const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: 'utf8', timeout: 30000 }).trim();
const [target, output, id] = process.argv.slice(2);
assert.ok(['node', 'ios', 'android', 'web'].includes(target));
const chunks = await artifacts();
const dir = mkdtempSync(join(tmpdir(), 'spinon-r12-'));

function browser() {
  const file = join(dir, 'index.html');
  writeFileSync(join(dir, 'web.js'), chunks.web.code);
  writeFileSync(join(dir, 'fixture.js'), readFileSync(new URL('./fixture.js', import.meta.url)));
  writeFileSync(file, `<!doctype html><meta charset="utf-8"><div id="app"></div>
    <script src="fixture.js"></script><script>
    globalThis.posts = 0;
    const post = MessagePort.prototype.postMessage;
    MessagePort.prototype.postMessage = function (...args) {
      posts++;
      return post.apply(this, args);
    };
    </script><script src="web.js"></script>`);
  return browserSession('r12', () => ['--allow-file-access', 'open', pathToFileURL(file).href], async command => {
    const call = async (...args) => (await command(...args)).trim();
    await call('wait', '#app button');
    const agent = JSON.parse(await call('eval', 'navigator.userAgent'));
    const engine = JSON.parse(await call('eval', '({ ...engine, order })'));
    verify('engine', engine);
    const first = await call('get', 'text', '#app button');
    await call('click', '#app button');
    await call('wait', '--fn', 'document.querySelector("#app button")?.textContent === "1"');
    const next = await call('get', 'text', '#app button');
    await call('eval', 'unmount()');
    const count = Number(await call('eval', 'document.getElementById("app").childNodes.length'));
    const posts = Number(await call('eval', 'globalThis.posts'));
    assert.deepEqual([first, next, count], ['0', '1', 0]);
    assert.ok(posts > 0);
    return { agent, first, next, remainingNodes: count, posts, engine };
  }, [() => rmSync(dir, {recursive:true, force:true})]);
}

async function execute() {
  const result = { target, bundles: Object.fromEntries(
    Object.entries(chunks).map(([key, chunk]) => [key, chunk.report])) };
  if (target === 'web') return { ...result, browser: await browser() };
  const rows = samples(chunks);
  result.rows = {};
  if (target === 'node') {
    result.runtime = { node: process.version, v8: process.versions.v8 };
    for (const [name, [init, check]] of rows) {
      const ctx = createContext({}, { microtaskMode: 'afterEvaluate' });
      runInContext(init, ctx, { timeout: 5000 });
      result.rows[name] = JSON.parse(runInContext('JSON.stringify(' + check + ')', ctx, { timeout: 5000 }));
    }
    return result;
  }
  assert.ok(id && output);
  const path = resolve(output, target + '-probe');
  const adb = (...args) => run('adb', '-s', id, ...args);
  const files = [];
  for (const [name, [init, check]] of rows) {
    for (const [part, code] of [['init', init], ['check', 'spinon.setText(JSON.stringify(' + check + '))']]) {
      const file = name + '-' + part + '.js';
      files.push(file);
      writeFileSync(join(dir, file), code);
    }
  }
  let remote;
  try {
    if (target === 'android') {
      assert.match(id, /^emulator-\d+$/);
      const tmp = adb('shell', 'mktemp -d /data/local/tmp/spinon-r12.XXXXXXXX');
      assert.match(tmp, /^\/data\/local\/tmp\/spinon-r12\.[a-zA-Z0-9]{8}$/);
      remote = tmp;
      adb('push', path, ...files.map(file => join(dir, file)), remote + '/');
      adb('shell', 'chmod 700 ' + remote + '/android-probe');
      result.api = adb('shell', 'getprop ro.build.version.sdk');
    }
    for (const name of rows.keys()) {
      const args = ['init', 'check'].map(part => join(remote || dir, name + '-' + part + '.js'));
      const raw = remote ? adb('shell', remote + '/android-probe', ...args)
        : run('xcrun', 'simctl', 'spawn', id, path, ...args);
      const lines = raw.split(/\r?\n/).map(line => JSON.parse(line));
      assert.equal(lines.length, 2);
      if (result.runtime) assert.deepEqual(lines[0], result.runtime);
      result.runtime = lines[0];
      result.rows[name] = lines[1];
    }
  } finally {
    if (remote) {
      adb('shell', 'rm -f', ...['android-probe', ...files].map(file => remote + '/' + file));
      adb('shell', 'rmdir', remote);
    }
  }
  return result;
}

try {
  const result = await execute();
  console.log(JSON.stringify(result, null, 2));
  for (const [name, row] of Object.entries(result.rows || {})) verify(name, row);
  if (target === 'ios' || target === 'android') {
    const { types } = result.rows.engine;
    for (const name of ['Intl', 'setTimeout', 'MessageChannel', 'setImmediate', 'process', 'fetch']) {
      assert.equal(types[name], 'undefined');
    }
    assert.equal(types.document, 'object');
  }
} finally {
  rmSync(dir, { recursive: true, force:true });
}
