import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {image,imageId,tile} from '../asset-urls/fixture.mjs';
import {address,file} from './fixture.mjs';

const read=key=>JSON.parse(readFileSync(join(process.argv[2],key+'.json')));
const before=read('before'),after=read('after');
assert.match(before.product,/^Chrome\/[\d.]+$/);
assert.match(before.sha256,/^[a-f0-9]{64}$/);
const pixels=[2,2,255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,128];
const start=['index.html','app.js'];
for(const data of [before,after]){
  assert.equal(data.product,before.product);
  assert.equal(data.sha256,before.sha256);
  assert.equal(data.png,digest(tile));
  const screens=[{id:'reference',initial:start,requests:[...start,'ui/asset.js',image],pixels}];
  let index=0;
  for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
    const web=platform==='web',vite=bundler==='vite';
    for(const kind of ['direct','address']){
      const item=data.builds[index++];
      const {lazy}=item;
      assert.match(lazy,vite?/^chunk-[\w-]+\.js$/:/^chunk-2\.js$/);
      const direct=kind==='direct',previous=!direct && data===before;
      const inline=web || (previous && vite);
      const resourceId=web?null:imageId;
      assert.deepEqual(item,{
        bundler,platform,kind,lazy,constructor:previous,inline,address:!inline,
        requests:previous?[]:[{file,line:1,column:direct?17:37,kind:direct?'static':'url',specifier:address,
          target:{kind:'image',file:image,resourceId}}],
        ...(!web && {owners:inline?[]:[lazy],object:inline?null:'sha256:'+digest(tile)}),
      });
      if(web){
        const initial=vite?start:[...start,'0.js'];
        screens.push({id:bundler+'-'+kind,initial,requests:[...initial,lazy],pixels});
      }
      if(direct)assert.deepEqual(item,before.builds[index-1]);
      else if(!previous)assert.equal(lazy,data.builds[index-2].lazy);
    }
  }
  assert.equal(data.builds.length,index);
  assert.deepEqual(data.screens,screens);
}
console.log('Chrome 기준과 두 웹 출력, 모바일의 PNG 바이트와 지연 소속 일치');
