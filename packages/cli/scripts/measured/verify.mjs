import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const [path,selected,system]=process.argv.slice(2);
const root=resolve(path);
const project=fileURLToPath(new URL('../../examples/measured/',import.meta.url));
const bundlers=['vite','rspack'],platforms=['web','android','ios'];
const json=(...parts)=>JSON.parse(readFileSync(join(root,...parts)));

// 모든 행의 시작 위치와 끝을 순서대로 계산한다. 이진 탐색과 관찰자 코드는 사용하지 않는다.
function expectedRows(top,height,selection) {
  const items=[];
  for(let i=0,y=0;i<10000;i++){
    const button=i%2?84:60;
    const size=button+12+(i===selection?48:0);
    items.push({i,y,button,size});
    y+=size;
  }
  const first=items.findIndex(r=>r.y+r.size>top);
  const end=items.findIndex(r=>r.y>=top+height);
  assert.ok(first>=0&&end>first);
  return items.slice(Math.max(first-2,0),end+2);
}

function verify(bundler,platform) {
  const web=platform==='web',apple=platform==='ios';
  const relative=join(bundler,platform);
  const scale=web?1:apple?3:2.625;
  const origin=web?0:apple?186:128;
  const build=json(relative,'build.json');
  assert.equal(build.entry,digest(readFileSync(join(project,'App.jsx'))));
  assert.equal(build.css,digest(readFileSync(join(project,'App.css'))));
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  let previous,priorIds,measured=0,geometry=0,axError=0,pixels=0,colorError=0,boxes=0;
  const steps=[];
  const stepped=json(relative,'stage-0.json').submitted!==undefined;
  if(stepped)assert.equal(platform,'android');
  for(let stage=0;stage<7;stage++) {
    const name='stage-'+stage;
    const {scene,rows,submitted}=json(relative,name+'.json');
    assert.equal(submitted!==undefined,stepped);
    if(stepped){
      const last=submitted.at(-1);
      assert.equal(last.revision,scene.revision);
      assert.equal(last.frame,scene.frame);
      assert.equal(last.count,scene.nodes.length);
      assert.deepEqual(last.sceneKey,scene.sceneKey);
      if(stage>=3&&stage<=5)assert.equal(scene.scroll[1],850);
      if(stage===3)assert.equal(scene.frame-previous.frame,2);
    }
    const png=decodeRgbaPng(readFileSync(join(root,relative,name+'.png')));
    const context=[bundler,platform,name].join(' ');
    const {viewport:[width,height],scroll:[x,y],nodes}=scene;
    assert.equal(scene.scale??1,scale);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.platform,platform);
    assert.equal(scene.generation,1);
    assert.equal(x,0);
    assert.equal(Math.round(height*scale),web?640:apple?2334:2209);
    assert.equal(Math.round(width*scale),web?360:apple?1206:1080);
    if(stage>=3&&stage<=5)assert.ok(y>300*scale&&y<500*scale);
    else assert.equal(y,0);
    if(previous){
      assert.equal(previous.pid,scene.pid);
      assert.equal(previous.app,scene.app);
      assert.ok(scene.revision>previous.revision);
      if(!web)assert.ok(scene.sceneKey.sequence>previous.sceneKey.sequence);
      if(![3,6].includes(stage))assert.deepEqual(scene.scroll,previous.scroll);
    }
    const selected=stage===1?2:stage===4?(web?8:apple?6:stepped?5:7):-1;
    const top=y/scale;
    const mounted=expectedRows(top,height,selected);
    // 첫 화면과 연속한 짧은 이동에서는 첫 행부터 마지막으로 본 행까지 모두 측정한다.
    assert.ok(mounted[0].i<=measured);
    if(stepped&&stage===3){
      // 한 번에 이동할 때는 먼저 기존 측정치와 미방문 행의 추정치로 범위를 정한다.
      assert.equal(measured,13);
      let index=0,y=0;
      while(y<top+height){
        y+=index<measured?(index%2?96:72):80;
        index++;
      }
      measured=index+2;
      assert.equal(measured,17);
      assert.equal(mounted.at(-1).i+1,16);
    }
    measured=Math.max(measured,mounted.at(-1).i+1);
    let total=(10000-measured)*80;
    for(let i=0;i<measured;i++)total+=(i%2?96:72)+(selected===i?48:0);
    const buttons=rows.filter(n=>web?n.tag==='button':n.role?.endsWith('Button'));
    const visible=mounted.filter(r=>web||r.y+6+r.button>top&&r.y+6<top+height);
    assert.deepEqual(buttons.map(b=>b.label),visible.map(({i})=>'곡 '+(i+1)),context);
    assert.deepEqual(rows.map(r=>r.label).filter(l=>/^선택 /.test(l)),
      selected<0?[]:['선택 '+(selected+1)]);
    let cursor=0;
    const take=(tag,parent,bounds)=>{
      const node=nodes[cursor++];
      assert.equal(node.tag,tag);
      if(parent!==null)assert.equal(node.parent,parent);
      if(bounds){
        boxes++;
        if(node.bounds===null)assert.equal(bounds[3],0);
        else for(const [j,value] of bounds.entries()){
          const delta=Math.abs(value-node.bounds[j]/scale);
          assert.ok(delta<0.51,[context,cursor,tag,j,value,node.bounds[j]/scale].join(' '));
          geometry=Math.max(geometry,delta);
        }
      }
      return node.node;
    };
    const main=take('main',null,[0,-top,width,total]);
    const list=take('div',main,[0,-top,width,total]);
    take('div',list,[0,-top,width,mounted[0].y]);
    const ids=new Map();
    for(const {i,y:offset,size,button} of mounted) {
      const start=offset-top;
      const wrapper=take('div',list,[0,start,width,size]);
      const content=take('div',wrapper,[0,start,width,size]);
      const control=take('button',content,[16,start+6,width-32,button]);
      const text=take('#text',control);
      ids.set(i,[wrapper,content,control,text]);
      if(priorIds?.has(i))assert.deepEqual(ids.get(i),priorIds.get(i),context+' '+i);
      if(i===selected){
        const p=take('p',content,[16,start+6+button,width-32,48]);
        take('#text',p);
      }
      const row=buttons.find(n=>n.label==='곡 '+(i+1));
      if(!row)continue;
      assert.ok(row.enabled);
      const from=web?start+6:Math.max(0,start+6);
      const to=web?from+button:Math.min(height,start+6+button);
      const coords=[16*scale,origin+from*scale,(width-16)*scale,origin+to*scale];
      const f=row.frame;
      for(const [n,value] of [f.x,f.y,f.x+f.width,f.y+f.height].entries()){
        const delta=Math.abs(value*(apple?scale:1)-coords[n]);
        assert.ok(delta<=1.001,[context,i,n,value,coords[n]].join(' '));
        axError=Math.max(axError,delta);
      }
      const center=start+6+button/2;
      if(center>=0&&center<height){
        const pixel=png.getPixel(Math.floor(50*scale),Math.floor(origin+center*scale));
        const expected=Buffer.from(i===selected?'087367ff':i%2?'192e60ff':'2346b5ff','hex');
        colorError=Math.max(colorError,...pixel.map((v,j)=>Math.abs(v-expected[j])));
        assert.ok(colorError<=1,context+' '+i+' '+colorError);
        pixels++;
      }
    }
    const after=mounted.at(-1).y+mounted.at(-1).size;
    take('div',list,[0,after-top,width,total-after]);
    assert.equal(cursor,nodes.length);
    steps.push({scroll:y,total,first:mounted[0].i+1,last:mounted.at(-1).i+1,buttons:buttons.length,selected:selected+1});
    previous=scene;
    priorIds=ids;
  }
  return {bundler,platform,boxes,geometry,axError,pixels,colorError,steps};
}

if(selected&&selected!=='--records-only'){
  assert.ok(bundlers.includes(selected)&&platforms.includes(system));
  const {compile}=await import('../../src/bundle.mjs');
  const {devCompiler}=await import('../../src/refresh.mjs');
  const build=json(selected,system,'build.json');
  const {report}=await devCompiler(compile,project,system,selected,'document')();
  assert.deepEqual(report.files,build.files);
  assert.deepEqual(report.modules.toSorted(),build.modules.toSorted());
}else{
  const results=[];
  for(const b of bundlers)for(const p of platforms){
    if(!selected)execFileSync(process.execPath,[fileURLToPath(import.meta.url),root,b,p],{stdio:'inherit'});
    results.push(verify(b,p));
  }
  if(json('vite','android','stage-0.json').submitted){
    // CLI가 사이의 제출을 읽지 못할 때 별도 호스트에서 모든 제출의 버튼 수를 센다.
    const trace=readFileSync(join(root,'trace','rows.txt'),'utf8').trim().split('\n');
    const counts=[13,13,12,12,13,16,15,15,15,13];
    assert.deepEqual(trace,counts.map((count,i)=>'rows '+count+' y '+(i>=5&&i<9?850:0)));
    for(let stage=0;stage<7;stage++){
      const {scene}=json('trace','stage-'+stage+'.json');
      const control=json('vite','android','stage-'+stage+'.json').scene;
      assert.equal(scene.frame,control.frame);
      assert.deepEqual(scene.scroll,control.scroll);
      assert.equal(scene.nodes.filter(n=>n.tag==='button').length,counts[scene.frame-1]);
      assert.deepEqual(scene.nodes.map(n=>n.bounds),control.nodes.map(n=>n.bounds));
    }
  }
  console.log(JSON.stringify(results,null,2));
}
