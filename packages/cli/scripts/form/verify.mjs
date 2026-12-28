import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const actions=['start','type','erase','select','replace','finish','end','set','back','clear'];
const values=['','7356','736','736','786','786','786','Done','Done',''];
const tags=['p','input','p','button','button'];
const aria=['staticText','textbox','staticText','button','button'];
const android=['TextView','EditText','TextView','Button','Button'].map(v=>'android.widget.'+v);
const apple=['AXStaticText','AXTextField','AXStaticText','AXButton','AXButton'];
const edges=([x,y,w,h])=>[x,y,x+w,y+h];
const entry=ext=>digest(readFileSync(new URL('../../examples/form/App.'+ext,import.meta.url)));

// 앱이 그린 출력의 잉크만 비교한다. 네이티브 입력 커서와 선택 손잡이는 포함하지 않는다.
function outputInk(image,box,top){
  const [x,y,right,bottom]=edges(box).map(Math.round);
  const indices=[];
  for(let j=y;j<bottom;j++)for(let i=x;i<right;i++){
    const [r,g,b]=image.getPixel(i,top+j);
    if(r<60&&g>85&&g<158&&b>70&&b<156)indices.push((j-y)*(right-x)+i-x);
  }
  assert.ok(indices.length>10,'출력 글자 없음');
  return digest(JSON.stringify(indices));
}

// 같은 문자열에서 선택 직전에 흰색이던 픽셀이 OS별 선택색으로 바뀐 영역을 센다.
function selectionPixels(before,after,box,top,platform){
  const [x,y,w,h]=box.map(Math.round);
  const [color,minimum]={
    web:['179,215,254,255',100],
    android:['204,234,231,255',1000],
    ios:['20,111,225,255',3000],
  }[platform];
  let count=0;
  for(let j=top+y;j<top+y+h;j++)for(let i=x;i<x+w;i++){
    if(after.getPixel(i,j).join()===color&&before.getPixel(i,j).join()==='255,255,255,255')count++;
  }
  assert.ok(count>=minimum,platform+' 선택 영역 '+count);
  return count;
}

export function verify(root,bundler,platform,read=readFileSync){
  const web=platform==='web',ios=platform==='ios';
  const scale=web?1:ios?3:2.625,origin=web?0:ios?186:128;
  const roles=web?tags:ios?apple:android;
  const load=file=>read(join(root,bundler,platform,file));
  const json=file=>JSON.parse(load(file+'.json'));
  const build=json('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.css,entry('css'));
  assert.equal(build.entry,entry('jsx'));
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  const inks=new Map();
  let previous,ids,before,selected,checked=0,maxError=0,offset=0;
  const check=(a,b,tag)=>{
    const error=Math.abs(a-b);
    assert.ok(error<=1,tag+' '+a+' != '+b);
    maxError=Math.max(error,maxError);
  };
  for(const [i,action] of actions.entries()){
    const stage='stage-'+i;
    const record=json(stage);
    const {scene,rows}=record;
    const label=platform+' '+bundler+' '+action;
    const end=i===6||i===7;
    const value=values[i];
    const labels=['Studio','Name',value||'Ready','Clear','Done'];
    const image=decodeRgbaPng(load(stage+'.png'));
    assert.deepEqual([image.width,image.height],web?[360,640]:ios?[1206,2622]:[1080,2400]);
    assert.equal(record.action,action);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.platform,platform);
    assert.equal(scene.scale??1,scale);
    assert.equal(scene.generation,1);
    assert.equal(scene.scroll[0],0);
    const scroll=scene.scroll[1];
    if(end){
      assert.ok(scroll>0);
      check(scroll,(1078-scene.viewport[1])*scale,label);
      offset=scroll;
    }else assert.equal(scroll,0);
    const changed=[1,2,4,7,9].includes(i);
    if(previous){
      if(changed)assert.ok(scene.revision>previous.revision,label);
      if(!web){
        assert.equal(scene.document,scene.sceneKey.document);
        assert.equal(scene.render,scene.sceneKey.render);
        if(changed){
          assert.ok(scene.document>previous.document&&scene.sceneKey.sequence>previous.sceneKey.sequence,label);
        }else assert.equal(scene.document,previous.document,label);
      }
    }
    if(!web&&['7356','736','786','Done','Ready','Name','Clear'].some(s=>JSON.stringify(scene).includes('"'+s+'"')))
      assert.fail('조사 결과에 편집 내용이나 라벨이 포함됨');
    const nodes=scene.nodes.filter(n=>tags.includes(n.tag));
    assert.deepEqual(nodes.map(n=>n.tag),tags);
    assert.deepEqual(nodes.map(n=>n.role),['paragraph','textbox','paragraph','button','button']);
    ids??=nodes.map(n=>n.node);
    assert.deepEqual(nodes.map(n=>n.node),ids);
    const visible=[];
    for(const [j,n] of nodes.entries()){
      assert.equal(n.disabled,false);
      if(!web)assert.deepEqual(n.accessibility,{role:aria[j],order:j,hasName:true,enabled:true,screenTitle:false,backTarget:false});
      const w=j===0||j===2?scene.viewport[0]-56:260;
      const reference=[28,[28,86,158,206,978][j],w,[42,56,32,56,56][j]].map(v=>v*scale);
      reference[1]-=scroll;
      edges(n.bounds).forEach((v,k)=>check(v,edges(reference)[k],label));
      const box=edges(n.bounds);
      if(!web){
        box[1]=Math.max(0,box[1]);
        box[3]=Math.min(scene.viewport[1]*scale,box[3]);
      }
      if(box[3]>box[1])visible.push({j,box});
    }
    const items=rows.filter(r=>roles.includes(r.role));
    assert.deepEqual(items.map(r=>r.label),visible.map(({j})=>labels[j]),label);
    for(const [k,{j,box}] of visible.entries()){
      const item=items[k];
      assert.equal(item.role,roles[j]);
      assert.equal(item.enabled,true);
      const {x,y,width,height}=item.frame;
      const actual=edges([x,y,width,height]).map(v=>v*(ios?scale:1));
      actual.forEach((v,t)=>check(v,box[t]+(t%2?origin:0),label));
      if(j===1){
        assert.equal(item.value,value||(web?'':'Name'));
        if(web&&i>=1&&i<=4){
          assert.equal(item.focused,true);
          assert.deepEqual(item.selection,[[4,4],[2,2],[1,2],[2,2]][i-1]);
        }
      }
      checked++;
    }
    if(i===2)before=image;
    if(i===3)selected=selectionPixels(before,image,nodes[1].bounds,origin,platform);
    if(platform==='android'){
      const focus=items.filter(r=>r.focused).map(r=>r.label);
      assert.deepEqual(focus,i===5?['Clear']:i>=1&&i<=4?['Name']:[],label);
      if(i===5)assert.deepEqual(record.keyboard,{afterEnter:true,afterDismiss:false});
    }
    const button=nodes[end?4:3];
    const base=end?[18,66,63,255]:[37,76,220,255];
    assert.deepEqual(button.background.map(v=>Math.round(v*255)),base,label);
    const [x,y,,height]=button.bounds;
    const rgb=Array.from(image.getPixel(Math.round(x+22*scale),origin+Math.round(y+height/2)));
    assert.deepEqual(rgb,platform==='android'&&i===5?[64,98,224,255]:base,label);
    if(!end){
      const mark=outputInk(image,nodes[2].bounds,origin);
      if(inks.has(value))assert.equal(mark,inks.get(value),label);
      inks.set(value,mark);
    }
    previous=scene;
  }
  assert.equal(new Set(inks.values()).size,5);
  return {bundler,platform,steps:actions.length,checked,selected,offset,maxError};
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const results=[];
  for(const b of ['vite','rspack'])for(const p of ['web','android','ios'])results.push(verify(process.argv[2],b,p));
  console.log(JSON.stringify(results,null,2));
}
