import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { writeLocalGraph } from '../../packages/cli/src/graph-files.mjs';

export const modules = {
  main: `import {value} from './shared.mjs';
    export function start(){return 40;}
    globalThis.mainUrl = import.meta.url;
    globalThis.order.push('main');
    globalThis.run = async () => {
      const [a,b,again] = await Promise.all([import('./lazy.mjs'), import('./lazy.mjs'), import('./shared.mjs')]);
      return [a === b, a.label, again.value === value, value(), globalThis.order.join()];
    };
    globalThis.bad = () => import('./bad.mjs');
    globalThis.denied = () => import('./missing.mjs');
    globalThis.withAttributes = () => import('./lazy.mjs', {with:{type:'json'}});
    globalThis.wrongFrom = () => import('./nested.mjs');`,
  shared: `import {start} from './main.mjs';
    globalThis.order = ['shared'];
    export const value = () => start() + 2;`,
  lazy: `globalThis.order.push('lazy');
    export const label = '한글';
    globalThis.lazyUrl = import.meta.url;
    globalThis.nested = () => import('./nested.mjs');`,
  nested: "export const loaded = 1;",
  bad: "globalThis.badCount = (globalThis.badCount || 0) + 1; throw new Error('lazy-failed');",
};
export const cycleObjects = Object.fromEntries(Object.entries(modules).map(([id,text])=>
  [id+'.js','sha256:'+createHash('sha256').update(text).digest('hex')]));

const edge = (kind, id) => ({ kind, specifier: './' + id + '.mjs', chunkId: id });
const dependencies = {
  main: [edge('static', 'shared'), edge('dynamic','shared'), edge('dynamic','lazy'), edge('dynamic','bad')],
  shared: [edge('static', 'main')],
  lazy: [edge('dynamic', 'nested')],
};

export async function reference(root) {
  const folder = join(root, 'reference');
  await mkdir(folder);
  for (const [id, code] of Object.entries(modules)) await writeFile(join(folder, id + '.mjs'), code);
  await import(pathToFileURL(join(folder, 'main.mjs')));
  assert.equal(globalThis.order.join(), 'shared,main');
  const trace = await globalThis.run();
  assert.deepEqual(trace, [true, '한글', true, 42, 'shared,main,lazy']);
  assert.deepEqual(await globalThis.run(), trace);
  const errors = await Promise.allSettled([globalThis.bad(), globalThis.bad()]);
  assert.equal(errors[0].status, 'rejected');
  assert.equal(errors[0].reason, errors[1].reason);
  assert.equal(globalThis.badCount, 1);
  return trace;
}

export function verification(trace) {
  return `
    (async () => {
      const expected = ${JSON.stringify(trace)};
      for (let i=0;i<2;i++) {
        const got = await run();
        if (JSON.stringify(got) !== JSON.stringify(expected)) throw Error(JSON.stringify(got));
      }
      if (mainUrl !== 'spinon:///chunks/main.mjs' || lazyUrl !== 'spinon:///chunks/lazy.mjs')
        throw Error('모듈 URL');
      if ((await nested()).loaded !== 1) throw Error('중첩 import');
      const errors = await Promise.allSettled([bad(), bad(), denied(), wrongFrom(), withAttributes(),
        import('./lazy.mjs')]);
      if (errors.some(r => r.status !== 'rejected') || errors[0].reason !== errors[1].reason ||
          errors[0].reason.message !== 'lazy-failed' || badCount !== 1 ||
          errors.slice(2).some(r => !(r.reason instanceof TypeError))) throw Error('잘못된 거부 ' + JSON.stringify(errors));
      globalThis.done = true;
    })().catch(error => globalThis.problem = String(error));
    //# sourceURL=spinon:///chunks/main.mjs
  `;
}

export async function sample(root, target, name, bootstrap) {
  const source = { ...modules };
  const entry = bootstrap ? 'boot' : 'main';
  if (bootstrap) source.boot = "import './main.mjs';" + bootstrap;
  if (name === 'static') source.main = "import './not-listed.mjs';" + source.main;
  if (name === 'extra') source.main = 'globalThis.ran=true; export function start() {}';
  if (name === 'link') source.main = "import {absent} from './shared.mjs'; globalThis.ran=true;" + source.main;
  if (name === 'syntax') source.lazy = 'export const invalid =';
  if (name === 'attributes') source.main = "import './shared.mjs' with {type:'json'};" + source.main;
  if (name === 'async') source.lazy = 'await 0;';
  if (name === 'reexport') source.main += "export * from './missing.mjs';";
  if (name === 'throws') source.main += "throw Error('entry-failed');";
  if (name === 'utf8') source.lazy = Buffer.from([0xff]);
  if (name === 'syntax' || name === 'async') source.main += 'globalThis.ran=true;';
  const files = new Map();
  const resources = Object.entries(source).map(([name, code]) => {
    const bytes = Buffer.from(code);
    const objectId = 'sha256:' + createHash('sha256').update(bytes).digest('hex');
    files.set(objectId, bytes);
    return { id: name + '.js', kind: 'javascript', objectId, mediaType: 'text/javascript' };
  });
  const manifest = {
    graphSchemaVersion: name === 'wrong-version' ? '1' : 1,
    applicationId: name === 'wrong-app' ? 'other' : target.applicationId,
    target: { platform: name === 'wrong-platform' ? 'other' : target.platform,
      architecture: name === 'wrong-abi' ? 'other' : target.architecture },
    runtimeId: target.runtimeId, snapshotId: name,
    features: [{ id: 'main', entryChunkId: entry }],
    chunks: Object.keys(source).map(id => ({
      id, kind: id === entry ? 'entry' : id === 'main' ? 'static' : id === 'shared' ? 'shared' : 'dynamic',
      moduleFormat: 'esm', javascriptResourceId: id + '.js',
      dependencies: id === 'boot' ? [edge('static','main')] : dependencies[id] ?? [], resourceIds: [],
    })),
    resources, objects: Array.from(files, ([id, bytes]) => ({ id, sizeBytes: bytes.length })),
  };
  if (name === 'envelope') manifest.channel = 'production';
  await writeLocalGraph(join(root,name), {manifest, files});
  if (name === 'tampered') {
    const id = resources[2].objectId;
    const bytes = files.get(id);
    bytes[0] ^= 1;
    await writeFile(join(root,name,'objects',id.slice(7)),bytes);
  }
}
