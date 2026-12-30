import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {compile} from '../../src/bundle.mjs';
import {digest} from '../../src/graph-files.mjs';
import {snapshot,webChunks} from '../../src/graph.mjs';
import {measurePacket} from '../../../../tools/css-reference/script-style-packet.mjs';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../tools/css-reference/chromium-session.mjs';
import {face,image} from './fixture.mjs';

const [out,mode,scene]=process.argv.slice(2);
assert.ok(!scene || ['folders','features'].includes(scene));
const features=scene==='features';
const fixture=features ? await import('../feature-entries/fixture.mjs') :
  scene ? await import('../style-folders/fixture.mjs') : await import('./fixture.mjs');
const {reference,styles,edit,project,save,checkInputs,runtimeId='runtime:0.1.0:chunk-styles'}=fixture;
assert.ok(out && ['before','after'].includes(mode));
mkdirSync(out);
const before=mode==='before';
const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-urls-')));
const runs=new Map();
const server=createServer((req,res)=>{
  const [,key,...parts]=req.url.split('/');
  const name=parts.join('/');
  const run=runs.get(key);
  if(!run || !Object.hasOwn(run.files,name))return res.writeHead(404).end();
  run.requests.push(name);
  const types={html:'text/html',css:'text/css',js:'text/javascript',ttf:'font/ttf',png:'image/png'};
  res.writeHead(200,{'Content-Type':types[name.split('.').at(-1)],'Cache-Control':'no-store'}).end(run.files[name]);
});

async function inspect(page,key,files){
  const requests=[];
  runs.set(key,{files,requests});
  const url='http://127.0.0.1:'+server.address().port+'/'+key+'/index.html';
  const query=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
    assert.equal(exceptionDetails,undefined,result.description);
    return result.value;
  };
  await page.send('Page.navigate',{url});
  for(let i=0;i<150;i++){
    if(await query('location.href==='+JSON.stringify(url)+' && document.readyState==="complete" && !!document.getElementById("go")'))break;
    await delay(30);
  }
  const initial=requests.slice();
  assert.ok(!initial.some(s=>s.endsWith('.css') || [image,face].includes(s)));
  await query('document.querySelector("#go").click()');
  for(let i=0;i<150;i++){
    if(await query('document.querySelector("#go").textContent==="Ready"') && requests.includes(image))break;
    await delay(30);
  }
  const measure=await query('('+ (async()=>{
    await document.fonts.ready;
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    const range=document.createRange();
    range.selectNodeContents(document.querySelector('#sample'));
    return {title:document.querySelector('#go').textContent,width:range.getBoundingClientRect().width,
      path:new URL(getComputedStyle(document.querySelector('#tile')).backgroundImage.slice(5,-2)).pathname.split('/').slice(2).join('/')};
  }).toString()+')()');
  assert.deepEqual(measure,{title:'Ready',width:80,path:image});
  for(const name of [image,face,...(key==='reference'?styles.slice(0,2):styles)])assert.equal(requests.filter(k=>k===name).length,1,name);
  const {data}=await page.send('Page.captureScreenshot',{format:'png',clip:{x:0,y:0,width:240,height:190,scale:1}});
  const png=Buffer.from(data,'base64');
  writeFileSync(join(out,key+'.png'),png);
  return {key,initial,requests,measure,sha256:digest(png)};
}

async function build(bundler,platform,record,root=dir){
  const result=await compile(root,platform,'production',bundler,true,'document');
  if(record && scene) {
    record.sources=result.styleSources;
    record.owners=result.deferredStyles;
    if(features)record.entries=result.featureEntries??null;
  }
  if(platform==='web'){
    const report=await webChunks(result);
    if(features && record)record.dependencies=report.featureDependencies??null;
    return result.files;
  }
  const {files,images,css,font,sheets,deferredStyles}=result;
  const graph=snapshot(files,platform,'dev.spinon.styles',runtimeId,images,css,font,sheets,deferredStyles,result.featureEntries);
  if(features && record && !before){
    const {featureDependencies}=await import('../../src/feature-entries.mjs');
    record.dependencies=featureDependencies(graph.manifest);
  }
  return graph;
}

async function observe({page,browserVersion}){
  await page.send('Page.enable');
  const rows=[await inspect(page,'reference',reference)],builds=[];
  for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
    const row={platform,bundler};
    builds.push(row);
    if(before && features){
      save(dir);
      const current=await build(bundler,platform,row);
      if(platform!=='web')row.manifest=current.manifest;
      continue;
    }
    if(before){
      for(const [id,changes] of checkInputs){
        const root=join(dir,bundler+'-'+platform+'-'+id);
        save(root,{...project,...changes});
        try{await build(bundler,platform,undefined,root);row[id]='ok';}
        catch(error){
          assert.equal(error.code,'BUILD');
          row[id]={code:error.code,message:error.message,details:error.details};
        }
      }
      continue;
    }
    save(dir);
    const first=await build(bundler,platform,row);
    if(platform==='web'){
      rows.push(await inspect(page,bundler,first));
      row.files=Object.keys(first).sort();
      continue;
    }
    writeFileSync(join(dir,edit.file),edit.bytes);
    const next=await build(bundler,platform);
    const objects=g=>Object.fromEntries(g.manifest.resources.map(r=>[r.id,r.objectId]));
    const prior=objects(first),candidate=objects(next);
    assert.deepEqual(Object.keys(prior),Object.keys(candidate));
    assert.deepEqual(Object.keys(prior).filter(k=>prior[k]!==candidate[k]),[edit.id]);
    const packet=await measurePacket(dir,bundler+'-'+platform,first,next,edit.id);
    Object.assign(row,{manifest:first.manifest,candidate,packet});
  }
  return {product:browserVersion.product,rows,builds};
}
try{
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const chromiumPath=await findChromiumExecutable();
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:observe});
  writeFileSync(join(out,'result.json'),JSON.stringify({...captureResult,sha256:await sha256File(chromiumPath)},null,2)+'\n');
  console.log(captureResult.product,captureResult.rows.length,captureResult.builds.length);
}finally{
  server.close();
  server.closeAllConnections();
  rmSync(dir,{recursive:true,force:true});
}
