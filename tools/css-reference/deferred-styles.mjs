import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {webChunks} from '../../packages/cli/src/graph.mjs';
import {findChromiumExecutable,runChromiumPage,sha256File} from './chromium-session.mjs';

const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-deferred-')));
const base='#go{box-sizing:border-box;width:116px;height:40px;color:red}';
const first='#go{height:48px;color:blue}';
const panel='@import "./child.css";#go{color:green}';
const child='#go{width:84px}';
const evaluate='globalThis.evaluations=(globalThis.evaluations??0)+1;'+
  'export const color=getComputedStyle(document.querySelector("#go")).color;';
const app="import './base.css';import {useState} from 'react';"+
  "export default function App(){const [title,set]=useState('Start');"+
  "async function open(){try{const m=await import('./panel.js');globalThis.sample=m.color;"+
  "set(old=>old+'+')}catch{set('Failed')}}return <button id='go' onClick={open}>{title}</button>}";
// 기준 HTML은 별도 link를 순서대로 준비한 뒤에만 원본 모듈을 요청한다.
const reference={'index.html':'<!doctype html><style>'+base+'</style><button id="go">Start</button>'+
  '<script type="module">const b=document.querySelector("#go");let opening;'+
  'async function load(){for(const href of ["first.css","panel.css"]){const link=document.createElement("link");'+
  'link.rel="stylesheet";link.media="not all";link.href=href;await new Promise(resolve=>{link.onload=resolve;document.head.append(link)})}'+
  'document.querySelectorAll("link").forEach(link=>link.media="all");return import("./panel.js")}'+
  'b.onclick=async()=>{const result=await(opening??=load());globalThis.sample=result.color;b.textContent+="+"}</script>',
  'first.css':first,'panel.css':panel,'child.css':child,'panel.js':evaluate};

const runs=new Map();
const server=createServer((req,res)=>{
  const [,key,name]=req.url.split('/');
  const run=runs.get(key);
  if (!run || !Object.hasOwn(run.files,name)) return res.writeHead(404).end();
  run.requests.push(name);
  const send=status=>{
    const mime=name.endsWith('.js')?'text/javascript':name.endsWith('.css')?'text/css':'text/html';
    res.writeHead(status,{'Content-Type':mime+';charset=utf-8','Cache-Control':'no-store'}).end(status===200?run.files[name]:'');
  };
  if (name===run.delayed && run.hold) run.pending.push(send);
  else send(200);
});
const delay=()=>new Promise(resolve=>setTimeout(resolve,25));
async function inspect(page,key,files,chunkId,fail) {
  const run={files,requests:[],hold:true,pending:[],delayed:fail||'panel.css'};
  runs.set(key,run);
  const url='http://127.0.0.1:'+server.address().port+'/'+key+'/index.html';
  const query=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
    assert.equal(exceptionDetails,undefined,result.description);
    return result.value;
  };
  async function sample(accept) {
    let state;
    for (let i=0;i<180;i++) {
      await delay();
      state=await query('(()=>{const n=document.querySelector("#go");if(!n||location.href!=='+JSON.stringify(url)+
        '||document.readyState!=="complete")return;const {width,height}=n.getBoundingClientRect();'+
        'return {text:n.textContent,width,height,color:getComputedStyle(n).color,seen:globalThis.sample??null,'+
        'count:globalThis.evaluations??0}})()');
      if (state && accept(state)) return state;
    }
    throw Error(key+' '+JSON.stringify({state,requests:run.requests}));
  }
  async function click() {
    const point=await query('(()=>{const b=document.querySelector("#go").getBoundingClientRect();return {x:b.x+10,y:b.y+10}})()');
    for (const type of ['mousePressed','mouseReleased']) {
      await page.send('Input.dispatchMouseEvent',{...point,type,button:'left',clickCount:1});
    }
  }
  await page.send('Page.navigate',{url});
  const before=await sample(s=>s.text==='Start');
  assert.deepEqual(before,{text:'Start',width:116,height:40,color:'rgb(255, 0, 0)',seen:null,count:0});
  assert.ok(!run.requests.includes('first.css') && !run.requests.includes('panel.css') && !run.requests.includes('child.css') && !run.requests.includes(chunkId));
  await click();
  if (!fail) await click();
  const waiting=await sample(()=>run.pending.length>0);
  assert.deepEqual(waiting,before);
  assert.ok(!run.requests.includes(chunkId));
  assert.equal(run.pending.length,1);
  run.hold=false;
  run.pending[0](fail?503:200);
  let rejected;
  if (fail) {
    rejected=await sample(s=>s.text==='Failed');
    assert.deepEqual(rejected,{...before,text:'Failed'});
    assert.ok(!run.requests.includes(chunkId));
    await click();
  }
  const text=fail?'Failed+':'Start++';
  const active=await sample(s=>s.text===text);
  assert.deepEqual(active,{text,width:84,height:48,color:'rgb(0, 128, 0)',seen:'rgb(0, 128, 0)',count:1});
  await click();
  const again=await sample(s=>s.text===text+'+');
  assert.deepEqual(again,{...active,text:text+'+'});
  const requests=Object.fromEntries(['first.css','panel.css','child.css',chunkId].map(id=>[id,run.requests.filter(n=>n===id).length]));
  assert.deepEqual(requests,{'first.css':fail==='first.css'?2:1,'panel.css':fail==='panel.css'||fail==='child.css'?2:1,
    'child.css':fail==='child.css'?2:1,[chunkId]:1});
  return {key,before,waiting,rejected,active,again,requests};
}

async function observe({page,browserVersion}) {
  await page.send('Page.enable');
  const rows=[await inspect(page,'reference',reference,'panel.js',false)];
  for (const bundler of ['vite','rspack']) {
    const result=await compile(dir,'web','production',bundler,true,'document');
    const {deferredStyles}=await webChunks(result);
    const [{chunkId,imports}]=deferredStyles;
    assert.deepEqual(imports.map(s=>s.resourceId),['first.css','panel.css']);
    for (const fail of [false,'panel.css','first.css','child.css']) {
      rows.push(await inspect(page,bundler+(fail?'-retry-'+fail:''),result.files,chunkId,fail));
    }
  }
  return {product:browserVersion.product,rows};
}
try {
  for (const [name,source] of Object.entries({'App.jsx':app,'panel.js':"import './first.css';import './panel.css';"+evaluate,
    'base.css':base,'first.css':first,'panel.css':panel,'child.css':child})) writeFileSync(join(dir,name),source);
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const chromiumPath=await findChromiumExecutable();
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:observe});
  console.log(JSON.stringify({...captureResult,sha256:await sha256File(chromiumPath)},null,2));
} finally {
  server.close();
  server.closeAllConnections();
  rmSync(dir,{recursive:true,force:true});
}
