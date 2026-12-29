import {readFileSync} from 'node:fs';
import {digest} from '../../src/graph-files.mjs';

export function sources(framework){
  const entry='App.'+(framework==='react'?'jsx':framework);
  const config={schemaVersion:1,renderer:'document',entry};
  if(framework!=='react')config.framework=framework;
  const files={'spinon.json':Buffer.from(JSON.stringify(config))};
  for(const name of [entry,'trace.js','App.css']){
    files[name]=readFileSync(new URL(name,import.meta.url));
  }
  const hashes=Object.fromEntries(Object.entries(files).map(([name,bytes])=>[name,digest(bytes)]));
  return {files,hashes};
}
export function runtime(framework){
  const files=['native/v8/src/spinon_abort_facade.inc','native/v8/src/spinon_dom_events.inc',
    'packages/'+framework+'/src/document.mjs','packages/renderer/src/document.mjs','packages/router/src/svelte.mjs'];
  return Object.fromEntries(files.map(name=>[name,digest(readFileSync(new URL('../../../../'+name,import.meta.url)))]));
}
