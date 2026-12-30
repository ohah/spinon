import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';

const base='.box{width:96px;height:32px;color:red}';
const style='.btn{width:72px;color:green}';
const first="import './base.css';import './row.module.css';";
const app=first+"import {useState} from 'react';"+
  "export default function App(){const [label,set]=useState('');"+
  "async function open(){const m=await import('./src/labels');set(old=>old?'':m.btn)}"+
  "return <><button id='go' onClick={open}>Open</button><div id='box' className={'box '+label}>"+
  "{label?'Loaded':'Start'}</div></>}";
const reference='<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
  '<style>'+base+style+'</style><button id="go">Open</button><div id="box" class="box">Start</div>'+
  '<script>document.querySelector("#go").onclick=()=>{const box=document.querySelector("#box");'+
  'box.textContent=box.classList.toggle("btn")?"Loaded":"Start"}</script>';

export async function observeShared({dir,page,publish,measure}) {
  async function observe(name) {
    await measure(page,name,'#box');
    async function inspect(expression) {
      const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
      assert.equal(exceptionDetails,undefined,result.description);
      return result.value;
    }
    const out=[];
    for (const text of ['Start','Loaded','Start']) {
      if (out.length) {
        const point=await inspect('(()=>{const r=document.querySelector("#go").getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}})()');
        for (const type of ['mousePressed','mouseReleased']) {
          await page.send('Input.dispatchMouseEvent',{...point,type,button:'left',clickCount:1});
        }
      }
      let sample;
      for (let i=0;i<100;i++) {
        await new Promise(resolve=>setTimeout(resolve,25));
        sample=await inspect('(()=>{const box=document.querySelector("#box");const {x,width,height}=box.getBoundingClientRect();'+
          'const styles=Array.from(document.styleSheets).flatMap(s=>Array.from(s.cssRules,r=>r.href).filter(Boolean).map(h=>new URL(h,location.href).pathname.split("/").pop()));'+
          'return {box:{text:box.textContent,x,width,height,color:getComputedStyle(box).color},sheets:document.styleSheets.length,styles}})()');
        if (sample?.box.text===text) break;
      }
      assert.equal(sample?.box.text,text);
      assert.equal(sample.sheets,1);
      out.push(sample);
    }
    return out;
  }
  publish('reference',{'index.html':reference});
  const expected=(await observe('reference')).map(r=>r.box);
  assert.deepEqual(expected.map(r=>[r.width,r.height,r.color]),[
    [96,32,'rgb(255, 0, 0)'],[72,32,'rgb(0, 128, 0)'],[96,32,'rgb(255, 0, 0)'],
  ]);
  mkdirSync(join(dir,'src'));
  const sources={'App.jsx':app,'base.css':base,'box.module.css':style,
    'row.module.css':'.row{composes:btn from "./box.module.css"}',
    'src/labels.js':"import '../base.css';import {btn} from '../box.module.css';export {btn}"};
  for (const [id,body] of Object.entries(sources)) writeFileSync(join(dir,id),body);
  const builds=[];
  for (const bundler of ['vite','rspack']) {
    const web=await compile(dir,'web','production',bundler,true,'document');
    const {styleImports}=await webChunks(web);
    const order=styleImports.map(r=>r.resourceId);
    assert.deepEqual(order,['base.css','spm-box.css','spm-row.css']);
    publish(bundler,web.files);
    const samples=await observe(bundler);
    assert.deepEqual(samples.map(s=>s.box),expected);
    for (const s of samples) assert.deepEqual(s.styles,order);
    const mobile=[];
    for (const platform of ['android','ios']) {
      const {files,images,css,font,sheets,styleImports:imports}=await compile(dir,platform,'production',bundler,true,'document');
      assert.deepEqual(imports,styleImports);
      const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
      const owners=manifest.chunks.filter(c=>c.resourceIds.includes('app.css')).map(c=>c.kind);
      const dynamic=manifest.chunks.flatMap(c=>c.dependencies.filter(d=>d.kind==='dynamic'));
      assert.deepEqual(owners,['entry']);
      assert.ok(dynamic.length);
      assert.deepEqual(manifest.resources.find(r=>r.id==='app.css').references.map(e=>e.resourceId),order);
      mobile.push({platform,owners,dynamic});
    }
    builds.push({bundler,samples,styleImports,mobile});
  }
  return {expected,builds};
}
