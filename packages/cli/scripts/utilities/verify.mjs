import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const [path,generated]=process.argv.slice(2);
const root=resolve(path);
const source=readFileSync(generated,'utf8');
assert.equal(digest(source),'c11cf6cff5c8e4b3053da8d328cda229884a6b59f9b4f3910d5b1a1f2023740b');
const css=source+readFileSync(new URL('App.css',import.meta.url),'utf8');
const entry=digest(readFileSync(new URL('App.jsx',import.meta.url)));
const result=[];
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const read=(file,p=platform)=>readFileSync(join(root,bundler,p,file));
  const json=(name,p)=>JSON.parse(read(name+'.json',p));
  const web=platform==='web',scale=web?1:platform==='ios'?3:2.625;
  const build=json('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.css,digest(css));
  assert.equal(build.entry,entry);
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  let previous,origin;
  const stages=['active','plain','restored',...(web?['wide','hover']:[])];
  let maxError=0,maxColorError=0;
  for(const stage of stages){
    const {rows,scene,style}=json(stage);
    const plain=stage==='plain',hover=stage==='hover',wide=hover||stage==='wide';
    const padding=plain?0:wide?24:16;
    const nodes=scene.nodes.filter(n=>n.tag!=='#text'&&n.tag!=='main');
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.platform,platform);
    assert.equal(scene.generation,1);
    assert.equal(scene.scale??1,scale);
    assert.deepEqual(nodes.map(n=>n.tag),['div','p','div','div','p','button']);
    const button=rows.find(n=>web?n.tag==='button':n.role?.endsWith('Button'));
    assert.ok(button.enabled);
    assert.equal(button.label,plain?'적용':'해제');
    const top=button.frame.y*(platform==='ios'?scale:1)-216*scale;
    origin??=top;
    assert.ok(Math.abs(origin-top)<1);
    if(previous) {
      assert.equal(scene.pid,previous.pid);
      if(!wide)assert.ok(scene.revision>previous.revision);
      if(!web)assert.ok(scene.sceneKey.sequence>previous.sceneKey.sequence);
      assert.deepEqual(scene.nodes.map(n=>n.node),previous.nodes.map(n=>n.node));
    }
    previous=scene;
    assert.equal(nodes[2].computed.display,plain?'block':'flex');
    assert.deepEqual(nodes[2].boxModel.padding,[padding,padding,padding,padding]);
    const expected=plain?[19,40,70,255]:[255,255,255,255];
    for(const i of [2,4])assert.deepEqual(nodes[i].computed.color.map(v=>Math.round(v*255)),expected);
    if(web){
      assert.equal(style.axes,'normal');
      assert.equal(style.width,wide?720:360);
      assert.equal(style.weight,plain?'400':'600');
      assert.equal(style.radius,plain?'0px':'6px');
      assert.equal(style.padding,padding+'px');
      assert.equal(style.hover,hover);
      assert.equal(style.hoverMedia,true);
      if(!plain){
        assert.equal(style.gap,'8px');
        assert.equal(style.align,'center');
      }
    }
    const chrome=json(stage,'web').rows;
    const fixed=[[0,0,320,264],[0,48,320,48],[0,96,280,104],
      [padding,plain?96:132,32,32],[plain?0:padding+40,plain?128:136,80,24],[0,216,160,48]];
    assert.equal(chrome.length,fixed.length);
    for(const [i,node] of nodes.entries()){
      const {x,y,width,height}=chrome[i].frame;
      assert.deepEqual([x,y,width,height],fixed[i]);
      assert.equal(node.bounds.length,4);
      for(const [k,v] of node.bounds.entries()){
        const error=Math.abs(v/scale-fixed[i][k]);
        assert.ok(error<0.51);
        maxError=Math.max(maxError,error);
      }
    }
    const png=decodeRgbaPng(read(stage+'.png'));
    const pixel=(x,y)=>png.getPixel(Math.floor(x*scale),Math.floor(y*scale+origin));
    const body=[241,245,249,255],orange=[255,160,82,255];
    assert.deepEqual(pixel(.5,96.5),plain?orange:body);
    assert.deepEqual(pixel(padding+16,plain?112:148),orange);
    const rgb=plain?body:hover?[0,82,184,255]:[0,113,223,255];
    const center=pixel(140,148);
    const error=Math.max(...center.map((v,i)=>Math.abs(v-rgb[i])));
    maxColorError=Math.max(maxColorError,error);
    assert.ok(error<=(web?0:2));
  }
  result.push({bundler,platform,stages:stages.length,boxes:stages.length*6,maxError,maxColorError});
}
console.log(JSON.stringify(result,null,2));
