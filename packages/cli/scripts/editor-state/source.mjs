import {readFileSync} from 'node:fs';
import {digest} from '../../src/graph-files.mjs';

export function sources(framework,location=import.meta.url){
  const entry='App.'+(framework==='react'?'jsx':framework);
  const config={schemaVersion:1,renderer:'document',entry};
  if(framework!=='react')config.framework=framework;
  const files={'spinon.json':Buffer.from(JSON.stringify(config))};
  for(const name of [entry,'trace.js','App.css']){
    files[name]=readFileSync(new URL(name,location));
  }
  const hashes=Object.fromEntries(Object.entries(files).map(([name,bytes])=>[name,digest(bytes)]));
  return {files,hashes};
}
