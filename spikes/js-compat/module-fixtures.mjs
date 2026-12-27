import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { captureViteResourceGraphJoin } from '../css-bundler/vite-resource-graph-join.mjs';
import { captureRspackResourceGraphJoin } from '../css-bundler/rspack-resource-graph-join.mjs';
import { writeLocalGraph } from '../css-bundler/local-graph.mjs';

const modules = {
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
const edge = (kind, id) => ({ kind, specifier: './' + id + '.mjs', chunkId: id });
const dependencies = {
  main: [edge('static', 'shared'), edge('dynamic','shared'), edge('dynamic','lazy'), edge('dynamic','bad')],
  shared: [edge('static', 'main')],
  lazy: [edge('dynamic', 'nested')],
};

async function reference(root) {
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

function verification(trace) {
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

async function sample(root, target, name) {
  const source = { ...modules };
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
    features: [{ id: 'main', entryChunkId: 'main' }],
    chunks: Object.keys(source).map(id => ({
      id, kind: id === 'main' ? 'entry' : id === 'shared' ? 'shared' : 'dynamic',
      moduleFormat: 'esm', javascriptResourceId: id + '.js',
      dependencies: dependencies[id] ?? [], resourceIds: [],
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

export async function buildCases(root, web = null) {
  const trace = await reference(root);
  console.log('node=' + JSON.stringify(trace));
  if (web) {
    for (const [name, code] of Object.entries(modules)) web.set('/raw/' + name + '.mjs', code);
    web.set('/raw/', '<!doctype html><script type="module" src="main.mjs"></script>');
  }
  const fixtureRoot = join(root,'input');
  await mkdir(join(fixtureRoot,'features'), {recursive:true});
  await writeFile(join(fixtureRoot,'index.js'), `
    export function loadLazyFeature() { return import('./features/lazy.js'); }
    globalThis.order = ['main'];
    const button = document.createElement('button');
    const text = document.createTextNode('대기');
    button.appendChild(text);
    (document.body || document).appendChild(button);
    let count = 0;
    async function activate() {
      const [a,b] = await Promise.all([loadLazyFeature(), loadLazyFeature()]);
      if (a !== b) throw Error('중복 namespace');
      text.nodeValue = a.label + (++count);
    }
    if (typeof spinon !== 'undefined') spinon.onEvent(activate);
    else button.addEventListener('click',activate);
  `);
  await writeFile(join(fixtureRoot,'features/lazy.js'), "globalThis.order.push('lazy');export const label = '열기';");
  const byTool = new Map();
  for (const [platform,architecture] of [['ios','arm64'],['android','arm64-v8a']]) {
    const dir = join(root,platform);
    await mkdir(dir);
    const localTarget = {applicationId:'net.example.app',platform,architecture,runtimeId:'runtime:test'};
    for (const [name, capture] of [['vite',captureViteResourceGraphJoin],['rspack',captureRspackResourceGraphJoin]]) {
      const {localGraph, joinedSnapshot} = await capture({fixtureRoot,localTarget});
      const fingerprints = localGraph.manifest.resources.map(r => [r.id, r.objectId]);
      if (byTool.has(name)) assert.deepEqual(fingerprints, byTool.get(name));
      else byTool.set(name, fingerprints);
      console.log('sha256=' + JSON.stringify({platform, name, fingerprints}));
      if (web && platform === 'ios') {
        const entry = joinedSnapshot.features.find(f => f.id === 'main').entryChunkId;
        const js = joinedSnapshot.chunks.find(c => c.id === entry).javascriptResourceId;
        const url = joinedSnapshot.resources.find(r => r.id === js).outputPath;
        web.set('/' + name + '/', '<!doctype html><meta charset="utf-8"><body><script type="module" src="' + url + '"></script>');
        for (const resource of joinedSnapshot.resources) {
          web.set('/' + name + '/' + resource.outputPath, localGraph.files.get('sha256:' + resource.sha256));
        }
      }
      assert.ok(localGraph.manifest.chunks.some(c => c.dependencies.some(d => d.kind === 'dynamic')));
      await writeLocalGraph(join(dir,name),localGraph);
    }
    for (const name of ['raw','static','extra','syntax','link','attributes','async','throws','tampered',
      'wrong-app','wrong-abi','wrong-platform','wrong-version','utf8','envelope','reexport']) await sample(dir,localTarget,name);
    await writeFile(join(dir,'verify.js'),verification(trace));
  }
}
