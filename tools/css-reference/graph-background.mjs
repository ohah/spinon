import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {measurePacket} from './script-style-packet.mjs';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';
import {digest} from '../../packages/cli/src/graph-files.mjs';

const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
const next=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGNwYGD4D4YMDP/////P0AAAOpwHumPVg4gAAAAASUVORK5CYII=','base64');
const imageId='spinon:///images/'+digest('tile.png')+'.png';
const image='url("./tile.png")';
const styles={
  offset:image+' 1px 1px no-repeat',
  repeat:image+' repeat',
  scaled:image+' 0 0 / 4px auto no-repeat',
  cover:image+' 0 0 / cover no-repeat',
  center:image+' 0 center / cover no-repeat',
  bottom:image+' 0 bottom / cover no-repeat',
  contain:image+' 0 0 / contain no-repeat',
  layers:image+' no-repeat,linear-gradient(blue,blue)',
  twice:image+' no-repeat,'+image+' 2px 2px no-repeat',
};
const css='body{margin:0;background:white}.tile{width:8px;height:6px}'+Object.entries(styles)
  .map(([id,value])=>'.'+id+'{background:'+value+'}').join('');
const classes=Object.keys(styles).map(name=>'tile '+name);
const markup=classes.map(name=>'<div class="'+name+'"></div>').join('');

// 캔버스는 화면에서 읽은 PNG의 압축만 푼다. CSS의 실제 합성은 Chrome에 맡긴다.
async function capture(page,measure,base) {
  const first=await measure(page,base,'.tile');
  assert.deepEqual([first.x,first.width,first.height],[0,8,6]);
  async function evaluate(expression) {
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
    assert.equal(exceptionDetails,undefined);
    return result.value;
  }
  await evaluate(`(async()=>{
    const image=new Image();image.src='./tile.png';await image.decode();
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
  })()`);
  const height=6*classes.length;
  const {data}=await page.send('Page.captureScreenshot',{format:'png',clip:{x:0,y:0,width:8,height,scale:1}});
  const rgb=await evaluate(`(async()=>{
    const img=new Image();img.src='data:image/png;base64,${data}';await img.decode();
    const ctx=new OffscreenCanvas(img.width,img.height).getContext("2d");
    ctx.drawImage(img,0,0);
    const bytes=ctx.getImageData(0,0,img.width,img.height).data;
    return Array.from({length:bytes.length/4},(_,i)=>Array.from(bytes.slice(4*i,4*i+3)));
  })()`);
  assert.equal(rgb.length,8*height);
  assert.deepEqual(rgb[9],[255,0,0]);
  assert.deepEqual(rgb[18],[255,255,127]);
  return Object.fromEntries(Object.keys(styles).map((name,i)=>[name,rgb.slice(i*48,i*48+48)]));
}

export async function observePng({dir,page,publish,measure,packet,urls=false}) {
  const write=(name,data)=>writeFileSync(join(dir,name),data);
  // 기준 HTML은 항상 큰따옴표와 ./를 사용한다.
  const addresses=["url(\"./tile.png\")","url(./tile.png)","url(tile.png)","url( \"tile.png\" )","URL( './tile.png' )","uRl(\n\t ./tile.png\f)","url('tile.png')","url(  tile.png  )","url(\"tile.png\")"];
  let index=0;
  const input=urls?css.replaceAll(image,()=>addresses[index++%addresses.length]):css;
  write('App.css',input);
  write('App.jsx','export default function App(){return <>'+markup.replaceAll('class=','className=')+'</>}');
  publish('reference',{'index.html':'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
    '<link rel="stylesheet" href="./app.css">'+markup,'app.css':css,'tile.png':tile});
  const reference=await capture(page,measure,'reference');
  const builds=[];
  for (const bundler of ['vite','rspack']) {
    write('tile.png',tile);
    const web=await compile(dir,'web','production',bundler,true,'document');
    await webChunks(web);
    assert.equal(web.files['app.css'],input);
    assert.deepEqual(web.files['tile.png'],tile);
    publish(bundler,web.files);
    const pixels=await capture(page,measure,bundler);
    assert.deepEqual(pixels,reference);
    const mobile=[];
    for (const platform of ['android','ios']) {
      async function build(png) {
        write('tile.png',png);
        const {files,images,css,font,sheets}=await compile(dir,platform,'production',bundler,true,'document');
        const graph=snapshot(files,platform,'dev.spinon.notes','runtime:0.1.0',images,css,font,sheets);
        const sheet=graph.manifest.resources.find(r=>r.id==='app.css');
        assert.deepEqual(sheet.references,[{kind:'asset-url',resourceId:imageId}]);
        assert.equal(css.split(imageId).length,classes.length+2);
        return graph;
      }
      const before=await build(tile),after=await build(next);
      const hashes=g=>Object.fromEntries(g.manifest.resources.map(r=>[r.id,r.objectId]));
      const prior=hashes(before),candidate=hashes(after);
      assert.deepEqual(Object.keys(prior),Object.keys(candidate));
      const changed=Object.keys(prior).filter(k=>prior[k]!==candidate[k]);
      assert.deepEqual(changed,[imageId]);
      if (urls) {
        write('App.css',css);
        const canonical=await build(tile);
        assert.deepEqual(canonical.manifest.resources,before.manifest.resources);
        write('App.css',input);
      }
      const size=packet?await measurePacket(dir,bundler+platform,before,after,imageId):undefined;
      mobile.push({platform,prior,candidate,changed,size});
    }
    builds.push({bundler,matched:classes.length*48,mobile});
  }
  return {png:digest(tile),reference,builds,...(urls && {input,addresses})};
}
