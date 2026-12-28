// SC-HTML-001에서 해석한 외부 모듈과 원본 맵에 남은 모듈을 따로 센다.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync,realpathSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname,join } from 'node:path';

const require = createRequire(import.meta.url);
const core = createRequire(require.resolve('@vue/runtime-core/package.json'));
const svelte = createRequire(require.resolve('svelte/package.json'));
const packages = {
  react:['19.2.8'], 'react-dom':['19.2.8'], 'react-reconciler':['0.33.0'], scheduler:['0.27.0'],
  '@vue/runtime-core':['3.5.48'], '@vue/runtime-dom':['3.5.48'],
  '@vue/reactivity':['3.5.48',core], '@vue/shared':['3.5.48',core],
  svelte:['5.63.0'], 'esm-env':['1.2.2',svelte],
  '@vue/compiler-sfc':['3.5.48'],vite:['8.3.1'],'@rspack/core':['2.2.7'],
};
export const digest = bytes=>createHash('sha256').update(bytes).digest('hex');

function installed(name) {
  assert.ok(Object.hasOwn(packages,name),name);
  const [version,resolveFrom=require]=packages[name];
  const file=resolveFrom.resolve(name==='esm-env' ? name : name+'/package.json');
  const path=dirname(file);
  const raw=readFileSync(join(path,'package.json'));
  const manifest=JSON.parse(raw);
  assert.equal(manifest.name,name);
  assert.equal(manifest.version,version);
  return {path,manifest,metadata:{name,version,manifestSha256:digest(raw)}};
}

export function expectedPackages(framework,platform,bundler) {
  const web=platform==='web';
  if (framework==='react') return ['react',web?'react-dom':'react-reconciler','scheduler'];
  if (framework==='vue') return ['@vue/runtime-core',...(web?['@vue/runtime-dom']:[]),'@vue/reactivity','@vue/shared'];
  assert.equal(framework,'svelte');
  return bundler==='rspack'?['svelte','esm-env']:['svelte'];
}

export function inspectDependencies(framework,report,map) {
  const {platform,bundler,mode,execution,renderer,modules}=report;
  assert.equal(mode,'production');
  assert.equal(renderer,'document');
  const web=platform==='web';
  assert.equal(execution,web?'browser':'spinon-js-runtime');
  assert.equal(modules.includes('spinon/renderer.mjs'),!web);
  assert.equal(modules.length,new Set(modules).size);
  assert.equal(map.sources.length,map.sourcesContent.length);
  assert.equal(map.sources.length,new Set(map.sources).size);
  const mapped=new Map(map.sources.map((name,i)=>[name,map.sourcesContent[i]]));
  for (const name of mapped.keys()) {
    assert.ok(modules.includes(name) || (bundler==='rspack' && name.startsWith('webpack/runtime/')),name);
  }
  if (framework==='react') {
    assert.ok(modules.includes('vendor/react/jsx-runtime.js'));
    assert.ok(modules.includes('vendor/scheduler/cjs/scheduler.production.js'));
    assert.ok(!modules.some(n=>n.endsWith('.development.js')));
    assert.equal(modules.includes(bundler==='vite'?'spinon/host':'spinon/document.mjs'),!web);
  } else {
    assert.equal(modules.includes('spinon/'+framework+'/document.mjs'),!web);
    if (framework==='svelte') {
      assert.ok(modules.includes('vendor/svelte/src/index-client.js'));
      assert.ok(!modules.includes('vendor/svelte/src/index-server.js'));
      assert.equal(modules.includes('spinon/svelte/renderer.mjs'),!web);
    }
  }
  const expected=expectedPackages(framework,platform,bundler);
  const records=new Map(expected.map(name=>[name,{...installed(name),files:[]}]));
  for (const id of modules.filter(n=>n.startsWith('vendor/')).sort()) {
    const [,name,part]=id.match(/^vendor\/((?:@[^/]+\/)?[^/]+)\/(.+)$/) || [];
    assert.ok(records.has(name),id);
    const {path,files}=records.get(name);
    assert.ok(!part.includes('\\') && !part.split('/').some(k=>!k || k==='..'||k==='.'));
    const file=realpathSync(join(path,part));
    assert.ok(file.startsWith(realpathSync(path)+'/'));
    const bytes=readFileSync(file);
    if (mapped.has(id)) assert.equal(digest(mapped.get(id)),digest(bytes),id);
    files.push([part,digest(bytes),mapped.has(id)]);
  }
  const libraries=Array.from(records,([name,{metadata,manifest,files}])=>{
    assert.ok(files.length,name);
    const uses=Object.keys({...manifest.dependencies,...manifest.peerDependencies}).filter(k=>records.has(k)).sort();
    return {...metadata,uses,reported:files.length,mapped:files.filter(row=>row[2]).length,
      filesSha256:digest(JSON.stringify(files))};
  });
  const tools=[bundler==='rspack'?'@rspack/core':bundler,...(framework==='vue'?['@vue/compiler-sfc']:framework==='svelte'?['svelte']:[])];
  return {tools:tools.map(name=>installed(name).metadata),libraries,modules:[...modules].sort(),
    mapped:[...mapped.keys()].sort()};
}
