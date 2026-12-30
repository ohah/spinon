import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';

const cli=fileURLToPath(new URL('../../../src/main.mjs',import.meta.url));
const template=`<div><p>{count}</p>
<button id="button" CLICK><span>버튼</span></button>
<a id="first" href="#one" CLICK><span>첫 링크</span></a>
<a id="second" href="#two" CLICK><span>다른 링크</span></a>
<a id="same" href="#one" CLICK><span>같은 주소</span></a>
<span id="text">글자</span></div>`;
const apps={
  react:['App.jsx',`import {useState} from 'react';
export default function App(){
  const [count,setCount]=useState(0);
  return (${template.replaceAll('CLICK','onClick={()=>setCount(v=>v+1)}')});
}`],
  vue:['App.vue',`<script setup>import {ref} from 'vue';const count=ref(0);</script>
<template>${template.replaceAll('CLICK','@click="count++"').replace('{count}','{{count}}')}</template>`],
  svelte:['App.svelte',`<script>let count=$state(0);</script>
${template.replaceAll('CLICK','onclick={()=>count++}')}`]
};
const css=`p,body{margin:0}
button,a,#text{box-sizing:border-box;display:none;position:absolute;top:100px;left:100px;width:200px;height:100px;padding:0;border:none}
button span,a span{display:block;width:100%;height:100%}`;

export const matrix=['vite','rspack'].flatMap(bundler=>Object.keys(apps).flatMap(framework=>
  ['default','browser'].map(mode=>({bundler,framework,mode}))));

export async function build({bundler,framework,mode},capture,executable=cli){
  const root=mkdtempSync(join(tmpdir(),'spinon-link-tap-'));
  try{
    const [entry,source]=apps[framework];
    const config={schemaVersion:1,renderer:'document',entry};
    if(framework!=='react')config.framework=framework;
    if(mode==='browser')config.webButtonTaps=mode;
    const app={[entry]:source,'spinon.json':JSON.stringify(config),'App.css':css};
    for(const [file,text] of Object.entries(app))writeFileSync(join(root,file),text);
    const input=Object.fromEntries(Object.entries(app).map(([file,text])=>[file,digest(text)]));
    const out=join(root,'out');
    const {data}=JSON.parse(execFileSync(process.execPath,[executable,'build','--project',root,
      '--platform','web','--bundler',bundler,'--out',out,'--json']));
    assert.deepEqual(data.files.map(f=>f.name),['app.js','app.js.map','index.html']);
    for(const file of data.files){
      const bytes=readFileSync(join(out,file.name));
      assert.equal(bytes.length,file.bytes);
      assert.equal(digest(bytes),file.sha256);
    }
    const map=JSON.parse(readFileSync(join(out,'app.js.map')));
    const index=map.sources.indexOf('spinon/touch.mjs');
    assert.equal(index>=0,mode==='default');
    const handler=index<0?null:digest(map.sourcesContent[index]);
    const result={bundler,framework,mode,input,handler,files:data.files};
    return capture?{...result,...await capture(join(out,'index.html'))}:result;
  }finally{rmSync(root,{recursive:true,force:true});}
}
