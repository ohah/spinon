import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';
import {originalCli,originalHash} from './archive.mjs';

const current=fileURLToPath(new URL('../../../src/main.mjs',import.meta.url));
const guard=new URL('../../../../platform/src/touch.mjs',import.meta.url);
const entries={
  react:['App.jsx',`import {useState} from 'react';
export default function App(){
  const [count,setCount]=useState(0);
  const hit=()=>setCount(n=>n+1);
  return <div><p>{count}</p><button onClick={hit}><span>A</span></button><button onClick={hit}>B</button></div>;
}`],
  vue:['App.vue',`<script setup>
import {ref} from 'vue';
const count=ref(0);
</script>
<template><div><p>{{count}}</p><button @click="count++"><span>A</span></button><button @click="count++">B</button></div></template>`],
  svelte:['App.svelte',`<script>
let count=$state(0);
</script>
<div><p>{count}</p><button onclick={()=>count++}><span>A</span></button><button onclick={()=>count++}>B</button></div>`]
};
const css=`body,p { margin:0; } p { height:100px; }
button { display:block; width:200px; height:100px; margin:0 auto; padding:0; }
button:first-of-type { display:var(--first,block); } span { display:block; }`;

// 비교 대상마다 앱을 새로 만든다. 원본과 번들, 소스맵에 들어간 처리기까지 같이 검사한다.
export const matrix=['vite','rspack'].flatMap(bundler=>[
  ['react','original'],['react','browser'],['react','default'],['vue','default'],['svelte','default']
].map(([framework,mode])=>({bundler,framework,mode})));

export async function build({bundler,framework,mode},observe){
  const dir=mkdtempSync(join(tmpdir(),'spinon-terminal-'));
  try{
    const [entry,source]=entries[framework];
    const config={schemaVersion:1,entry,renderer:'document'};
    if(framework!=='react')config.framework=framework;
    if(mode==='browser')config.webButtonTaps='browser';
    const app={[entry]:source,'App.css':css,'spinon.json':JSON.stringify(config)};
    for(const [file,text] of Object.entries(app))writeFileSync(join(dir,file),text);
    const cli=mode==='original'?originalCli(dir):current;
    const out=join(dir,'web');
    const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',dir,
      '--platform','web','--bundler',bundler,'--out',out,'--json']));
    const load=file=>readFileSync(join(out,file));
    assert.deepEqual(data.files.map(f=>f.name),['app.js','app.js.map','index.html']);
    for(const f of data.files){
      const bytes=load(f.name);
      assert.equal(bytes.length,f.bytes);
      assert.equal(digest(bytes),f.sha256);
    }
    const map=JSON.parse(load('app.js.map'));
    const handler=mode==='original'?originalHash:mode==='browser'?null:digest(readFileSync(guard));
    for(const id of ['spinon/touch.mjs','spinon/web-touch.mjs']){
      assert.equal(map.sources.filter(key=>key===id).length,Number(handler!==null));
    }
    if(handler)assert.equal(digest(map.sourcesContent[map.sources.indexOf('spinon/touch.mjs')]),handler);
    const input=Object.fromEntries(Object.entries(app).map(([file,text])=>[file,digest(text)]));
    const details={bundler,framework,mode,input,handler,files:data.files};
    return observe?{...details,...await observe(join(out,'index.html'))}:details;
  }finally{
    rmSync(dir,{recursive:true,force:true});
  }
}
