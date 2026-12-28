import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';
import {picture} from './input.mjs';

const root=resolve(process.argv[2]);
const input=file=>readFileSync(new URL(file,import.meta.url),'utf8');
const labels=['준비','처음','재사용','교체','오류 복구','다시 받기'];
const requests=['/a.png','/slow.png','/b.png','/broken.png','/filter.png','/short.png','/long.png',
  '/missing.png','/redirect.png','/oversized.png','/a.png'];
const finished=[requests[0],requests[2],requests[1],...requests.slice(3)];
const expected=[[48,32,[19,60,125]],[72,48,[10,123,86,255]],[60,36,[226,95,25]]];
const hashes=expected.map(([width,height,color])=>{
  const data=picture(width,height,color);
  const decoded=decodeRgbaPng(data);
  assert.equal(decoded.width,width);
  assert.equal(decoded.height,height);
  assert.deepEqual(Array.from(decoded.getPixel(width/2,height/2)),[...color.slice(0,3),255]);
  return digest(data);
});
const results=[];
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const read=name=>readFileSync(join(root,bundler,platform,name));
  const json=name=>JSON.parse(read(name+'.json'));
  const build=json('build');
  const web=platform==='web',apple=platform==='ios';
  const scale=web?1:apple?3:2.625;
  assert.equal(build.device.scale,scale);
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.match(build.origin,/^http:\/\/127\.0\.0\.1:\d+$/);
  assert.match(build.bundle,/^[a-f0-9]{64}$/);
  assert.equal(build.entry,digest(input('App.jsx').replace('ORIGIN',build.origin)));
  assert.equal(build.css,digest(input('App.css')));
  assert.deepEqual(build.inputs,hashes);
  if(web)assert.match(build.device.version,/HeadlessChrome\/159\./);
  const steps=[];
  for(const [i,label] of labels.entries()){
    const name='stage-'+i,context=bundler+' '+platform+' '+name;
    const data=json(name);
    const count=[0,1,1,3,10,11][i];
    assert.deepEqual(data.requests.map(r=>r.path),requests.slice(0,count),context);
    assert.ok(data.requests.every(r=>r.method==='GET'&&r.authorized===false));
    assert.deepEqual(data.finished,finished.slice(0,count),context);
    assert.ok(data.rows.some(r=>r.label===label));
    const next=data.rows.find(r=>r.label==='다음'&&(web?r.tag==='button':r.role?.endsWith('Button')));
    assert.equal(next.enabled,i<5);
    const images=data.rows.filter(r=>web?r.tag==='img':apple?r.role==='AXImage':r.role==='android.widget.ImageView');
    assert.equal(images.length,i?1:0);
    const png=decodeRgbaPng(read(name+'.png'));
    if(!i){
      steps.push({label,count});
      continue;
    }
    const image=images[0];
    assert.equal(image.label,'표지');
    const [width,height,color]=expected[[null,0,0,1,1,2][i]];
    if(web)assert.equal(image.image,width);
    const {x,y,width:w,height:h}=image.frame;
    const origin=web?0:apple?186:128;
    const box=[20*scale,112*scale+origin,(20+width)*scale,(112+height)*scale+origin];
    const error=Math.max(...[x,y,x+w,y+h].map((v,n)=>Math.abs(v*(apple?scale:1)-box[n])));
    assert.ok(error<=1,context+' '+error);
    const pixel=Array.from(png.getPixel(Math.floor((box[0]+box[2])/2),Math.floor((box[1]+box[3])/2)));
    const reference=[...color.slice(0,3),255];
    assert.ok(pixel.every((v,n)=>Math.abs(v-reference[n])<=1),context+' '+pixel);
    steps.push({label,count,error,pixel});
  }
  results.push({bundler,platform,steps});
}
console.log(JSON.stringify(results,null,2));
