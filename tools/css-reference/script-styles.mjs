// JS 의존성을 거친 결과를 독립적인 세 개의 link, 모바일의 참조 순서와 비교한다.
import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {measurePacket} from './script-style-packet.mjs';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';
import {findChromiumExecutable,runChromiumPage,sha256File} from './chromium-session.mjs';

const chromiumPath=await findChromiumExecutable();
const sha256=await sha256File(chromiumPath);
const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-style-order-')));
const pages=new Map();
const server=createServer((req,res)=>{
  const body=pages.get(req.url);
  if (!body) return res.writeHead(404).end();
  const type=req.url.endsWith('.png')?'image/png':req.url.endsWith('.css')?'text/css':req.url.endsWith('.js')?'text/javascript':'text/html';
  res.writeHead(200,{'Content-Type':type==='image/png'?type:type+';charset=utf-8','Cache-Control':'no-store'}).end(body);
});
function publish(base,files) {
  for (const [id,body] of Object.entries(files)) pages.set('/'+base+'/'+id,body);
}
async function measure(page,base,selector='.tag') {
  const url='http://127.0.0.1:'+server.address().port+'/'+base+'/index.html';
  await page.send('Page.navigate',{url});
  for (let i=0;i<100;i++) {
    await new Promise(resolve=>setTimeout(resolve,25));
    const {result}=await page.send('Runtime.evaluate',{returnByValue:true,expression:
      '(()=>{const n=document.querySelector('+JSON.stringify(selector)+');if(location.href!=='+JSON.stringify(url)+
      '||document.readyState!=="complete"||!n)return;const {x,width,height}=n.getBoundingClientRect();'+
      'return {x,width,height,color:getComputedStyle(n).color,text:n.textContent}})()'});
    if (result.value) return result.value;
  }
  throw Error('페이지에 비교할 요소가 없습니다. '+base);
}
async function observe({page,browserVersion}) {
  await page.send('Page.enable');
  await page.send('Emulation.setDeviceMetricsOverride',{width:320,height:480,deviceScaleFactor:1,mobile:true});
  if (process.argv.includes('--png')) {
    const {observePng}=await import('./graph-background.mjs');
    const rows=await observePng({dir,page,publish,measure,packet:process.argv.includes('--packet'),
      urls:process.argv.includes('--urls')});
    return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
  }
  if (process.argv.includes('--shared')) {
    const {observeShared}=await import('./shared-styles.mjs');
    const rows=await observeShared({dir,page,publish,measure});
    return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
  }
  if (process.argv.includes('--files')) {
    const {observeFiles}=await import('./class-files.mjs');
    const rows=await observeFiles({dir,page,publish,measure,packet:process.argv.includes('--packet')});
    return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
  }
  if (process.argv.includes('--scope')) {
    const {observeScope}=await import('./class-scope.mjs');
    const rows=await observeScope({dir,page,publish,measure});
    return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
  }
  if (process.argv.includes('--classes')) {
    const {observeClasses}=await import('./class-modules.mjs');
    const rows=await observeClasses({dir,page,publish,measure,packet:process.argv.includes('--packet'),
      compose:process.argv.includes('--compose')});
    return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
  }
  const order=['base.css','component.css','last.css'];
  const previous=new Map(),rows=[];
  for (const margin of [9,27]) {
    const styles={
      'base.css':'.tag {height:32px;color:red}',
      'component.css':'.tag {margin-left:'+margin+'px;color:blue}',
      'last.css':'.tag {width:78px;color:green}',
    };
    const files={...styles,
      'App.jsx':"import './base.css';\nimport {Box} from './part';\nimport './last.css';\nexport default function App(){return <Box />}\n",
      'part.jsx':"import './component.css';\nexport function Box(){return <div className='tag'>Example</div>}\n",
    };
    for (const [id,body] of Object.entries(files)) writeFileSync(join(dir,id),body);
    publish('reference',{...styles,'index.html':'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
      order.map(id=>'<link rel="stylesheet" href="./'+id+'">').join('')+'<main><div class="tag">Example</div></main>'});
    const reference=await measure(page,'reference');
    assert.deepEqual(reference,{x:8+margin,width:78,height:32,color:'rgb(0, 128, 0)',text:'Example'});
    const builds=[];
    for (const bundler of ['vite','rspack']) {
      const web=await compile(dir,'web','production',bundler,true,'document');
      const report=await webChunks(web);
      assert.deepEqual(report.styleImports.map(r=>r.resourceId),order);
      publish(bundler,web.files);
      const rendered=await measure(page,bundler);
      assert.deepEqual(rendered,reference);
      const mobile=[];
      for (const platform of ['android','ios']) {
        const {files,images,css,font,sheets}=await compile(dir,platform,'production',bundler,true,'document');
        const graph=snapshot(files,platform,'dev.spinon.notes','runtime:0.1.0',images,css,font,sheets);
        const {manifest}=graph;
        const entry=manifest.resources.find(r=>r.id==='app.css');
        assert.deepEqual(entry.references,order.map(resourceId=>({kind:'stylesheet-import',resourceId})));
        const key=bundler+platform;
        const prior=previous.get(key),old=prior?.hashes;
        const hashes=Object.fromEntries(manifest.resources.map(r=>[r.id,r.objectId]));
        const changed=old && Object.keys(hashes).filter(id=>old[id]!==hashes[id]);
        if (old) {
          assert.deepEqual(Object.keys(hashes),Object.keys(old));
          assert.deepEqual(changed,['component.css']);
        }
        const packet=old && process.argv.includes('--packet') ? await measurePacket(dir,key,prior.graph,graph) : undefined;
        previous.set(key,{graph,hashes});
        mobile.push({platform,order:entry.references.map(r=>r.resourceId),component:hashes['component.css'],changed,packet});
      }
      builds.push({bundler,rendered,mobile});
    }
    rows.push({margin,reference,builds});
  }
  return {product:browserVersion.product,sha256,viewport:[320,480],scale:1,rows};
}
try {
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:observe});
  console.log(JSON.stringify(captureResult,null,2));
} finally {
  server.close();
  rmSync(dir,{recursive:true,force:true});
}
