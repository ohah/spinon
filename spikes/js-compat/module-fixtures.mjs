import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import assert from 'node:assert/strict';
import { cycleObjects,modules,reference,verification,sample } from './module-cycle.mjs';
import { captureViteResourceGraphJoin } from '../css-bundler/vite-resource-graph-join.mjs';
import { captureRspackResourceGraphJoin } from '../css-bundler/rspack-resource-graph-join.mjs';
import { writeLocalGraph } from '../css-bundler/local-graph.mjs';

export async function buildCases(root, web = null) {
  const trace = await reference(root);
  console.log('node=' + JSON.stringify(trace));
  console.log('cycle='+JSON.stringify(cycleObjects));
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
