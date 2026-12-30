import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';
import {findChromiumExecutable,runChromiumPage,sha256File} from './chromium-session.mjs';

const canonical={
  'app.css':'@import "./first.css";\r\n@import "./last.css";',
  'first.css':'@import "./size.css";#box{color:red;height:44px}',
  'size.css':'#box{width:118px;height:21px}',
  'last.css':'#box{color:green}',
};
const inputs={...canonical,
  'app.css':"@import url(first.css);\r\n@import './last.css';",
  'first.css':'@import URL( "./size.css" );#box{color:red;height:44px}',
};
const full=process.argv[2]!=='--baseline';
const hosts=new Map([['reference',{'index.html':'<!doctype html><link rel="stylesheet" href="./app.css"><p id="box">Ready</p>',...inputs}]]);
const requests=new Map();
const server=createServer((req,res)=>{
  const [,key,id]=req.url.split('/');
  const files=hosts.get(key);
  if (!files || !Object.hasOwn(files,id)) return res.writeHead(404).end();
  if (id.endsWith('.css')) requests.get(key).push(id);
  const type=id.endsWith('.css')?'text/css':id.endsWith('.js')?'text/javascript':'text/html';
  res.writeHead(200,{'Content-Type':type+';charset=utf-8','Cache-Control':'no-store'}).end(files[id]);
});
async function observe({page,browserVersion}) {
  await page.send('Page.enable');
  const rows=[];
  for (const key of hosts.keys()) {
    requests.set(key,[]);
    const url='http://127.0.0.1:'+server.address().port+'/'+key+'/index.html';
    await page.send('Page.navigate',{url});
    let value;
    for (let i=0;i<200&&!value;i++) {
      await new Promise(resolve=>setTimeout(resolve,25));
      const expression='(()=>{const n=document.querySelector("#box");if(!n||document.readyState!=="complete"||location.href!=='+
        JSON.stringify(url)+')return;const {width,height}=n.getBoundingClientRect();return {width,height,color:getComputedStyle(n).color}})()';
      const {result}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
      value=result.value;
    }
    assert.deepEqual(value,{width:118,height:44,color:'rgb(0, 128, 0)'});
    const fetched=requests.get(key).sort();
    assert.deepEqual(fetched,Object.keys(inputs).sort());
    rows.push({key,...value,fetched});
  }
  return {product:browserVersion.product,rows};
}
const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-import-')));
const write=files=>{
  for (const [name,body] of Object.entries(files)) writeFileSync(join(dir,name==='app.css'?'App.css':name),body);
};
const builds=[];
try {
  writeFileSync(join(dir,'App.jsx'),'export default function App(){return <p id="box">Ready</p>}');
  for (const bundler of ['vite','rspack']) for (const platform of ['web','android','ios']) {
    const build=()=>compile(dir,platform,'production',bundler,true,'document');
    write(inputs);
    if (!full) {
      await assert.rejects(build(),error=>{
        builds.push({bundler,platform,code:error.code,details:error.details});
        return error.code==='BUILD';
      });
      continue;
    }
    const bundle=await build();
    if (platform==='web') {
      await webChunks(bundle);
      for (const [file,body] of Object.entries(inputs)) assert.equal(bundle.files[file],body);
      hosts.set(bundler,bundle.files);
      builds.push({bundler,platform,original:true});
    } else {
      function resources({files,images,css,font,sheets}) {
        const g=snapshot(files,platform,'example','dev',images,css,font,sheets);
        return g.manifest.resources.filter(s=>s.kind==='stylesheet').map(({id,objectId,references=[]})=>{
          assert.equal(g.files.get(objectId).toString(),canonical[id]);
          return {id,objectId,imports:references.map(r=>r.resourceId)};
        });
      }
      const styles=resources(bundle);
      write(canonical);
      assert.deepEqual(styles,resources(await build()));
      assert.equal(styles.length,4);
      builds.push({bundler,platform,styles});
    }
  }
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const chromiumPath=await findChromiumExecutable();
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:observe});
  console.log(JSON.stringify({inputs,canonical,builds,...captureResult,sha256:await sha256File(chromiumPath)},null,2));
} finally {
  server.close();
  server.closeAllConnections();
  rmSync(dir,{recursive:true,force:true});
}
