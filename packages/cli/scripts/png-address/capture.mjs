import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {compile} from '../../src/bundle.mjs';
import {digest} from '../../src/graph-files.mjs';
import {snapshot,webChunks} from '../../src/graph.mjs';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../tools/css-reference/chromium-session.mjs';
import {image,imageId,save} from '../asset-urls/fixture.mjs';
import {direct,file,project,reference} from './fixture.mjs';

const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-png-')));
const routes=new Map();
const server=createServer((req,res)=>{
  const [,id,...rest]=req.url.split('/');
  const name=rest.join('/'),run=routes.get(id);
  if(!run || !Object.hasOwn(run.files,name))return res.writeHead(404).end();
  run.requests.push(name);
  const type={html:'text/html',js:'text/javascript',png:'image/png'}[name.split('.').at(-1)];
  res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'}).end(run.files[name]);
});
async function inspect(page,id,files){
  const requests=[];
  routes.set(id,{requests,files});
  const url='http://127.0.0.1:'+server.address().port+'/'+id+'/index.html';
  const query=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
    assert.equal(exceptionDetails,undefined,result.description);
    return result.value;
  };
  await page.send('Page.navigate',{url});
  for(let i=0;i<160;i++){
    if(await query('location.href==='+JSON.stringify(url)+' && document.readyState==="complete" && !!document.querySelector("#go")'))break;
    await delay(25);
  }
  assert.equal(await query('location.href'),url);
  assert.equal(await query('!!document.querySelector("#spot")'),false);
  const initial=requests.slice();
  await query('document.querySelector("#go").click()');
  for(let i=0;i<160;i++){
    if(await query('document.querySelector("#spot")?.naturalWidth>0'))break;
    await delay(25);
  }
  const pixels=await query(`(()=>{
    const img=document.querySelector('#spot');
    const c=document.createElement('canvas').getContext('2d');
    c.drawImage(img,0,0);
    return [img.naturalWidth,img.naturalHeight,...c.getImageData(0,0,2,2).data];
  })()`);
  return {id,initial,requests,pixels};
}

async function observe({page,browserVersion}){
  await page.send('Page.enable');
  const screens=[await inspect(page,'reference',reference)],builds=[];
  for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
    for(const [kind,input] of [['direct',direct],['address',project]]){
      save(root,input);
      const build=await compile(root,platform,'production',bundler,true,'document');
      const {files,images,projectSources:{imports,modules}}=build;
      const lazy=modules.find(m=>m.file===file).outputChunkIds[0];
      const source=files[lazy];
      const result={bundler,platform,kind,lazy,requests:imports.filter(r=>r.file===file),
        inline:source.includes('data:image/png'),constructor:/new URL\s*\(/.test(source),address:source.includes(imageId)};
      if(platform==='web'){
        await webChunks(build);
        screens.push(await inspect(page,bundler+'-'+kind,files));
      }else{
        const {manifest}=snapshot(files,platform,'dev.spinon.png','runtime:0.1.0',images);
        result.owners=manifest.chunks.filter(c=>c.resourceIds.includes(imageId)).map(c=>c.id);
        result.object=manifest.resources.find(r=>r.id===imageId)?.objectId??null;
      }
      builds.push(result);
    }
  }
  return {product:browserVersion.product,screens,builds};
}
try{
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const chromiumPath=await findChromiumExecutable();
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:observe});
  const record={...captureResult,sha256:await sha256File(chromiumPath),png:digest(project[image])};
  writeFileSync(process.argv[2],JSON.stringify(record,null,2)+'\n',{flag:'wx'});
  console.log(record.product,record.screens.length,record.builds.length);
}finally{
  server.close();
  server.closeAllConnections();
  rmSync(root,{recursive:true,force:true});
}
