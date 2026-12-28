import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const root=process.argv[2];
const roles=['staticText','image','textbox','button','button','list','listitem','listitem','link'];
const tags=['p','img','input','button','button','ul','li','li','a'];
const apple=['Heading','Image','TextField','Button','Button','Group','StaticText','StaticText','Link'];
const google=['TextView','ImageView','EditText','Button','Button','ListView','TextView','TextView','TextView'];
const edges=([x,y,w,h])=>[x,y,x+w,y+h];
let checks=0,maxError=0;
for(const bundler of ['vite','rspack'])for(const platform of ['android','ios']){
  const ios=platform==='ios';
  let last=0,sequence=0;
  for(let step=0;step<3;step++){
    const path=join(root,bundler,platform,String(step));
    const record=JSON.parse(readFileSync(path+'.json','utf8'));
    assert.deepEqual([record.platform,record.bundler,record.step,record.checked],[platform,bundler,step,true]);
    const png=readFileSync(path+'.png');
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],ios?[1206,2622]:[1080,2400]);
    const {scene,rows}=record;
    assert.equal(scene.source,'gpu-submit');
    assert.equal(scene.scale,ios?3:2.625);
    assert.ok(scene.revision>last&&scene.sceneKey.sequence>sequence);
    last=scene.revision;
    sequence=scene.sceneKey.sequence;
    const active=step===1;
    const labels=['조사 시험','확인 그림','입력 이름',active?'원래대로':'변경하기',active?'제출하기':'',
      '고정 목록','첫 행','마지막 행','복귀 링크'];
    const json=JSON.stringify(scene);
    for(const word of [...labels,'입력 안내','숨은 본문','private-value','private-destination'].filter(Boolean)){
      assert.ok(!json.includes(word));
    }
    const nodes=scene.nodes.filter(n=>n.accessibility!==null);
    assert.deepEqual(nodes.map(n=>n.tag),tags);
    assert.equal(scene.nodes.length,20);
    const surface=rows.findIndex(r=>r.role==='android.view.SurfaceView');
    if(!ios)assert.equal(rows[surface].frame.y,128);
    const items=rows.slice(surface+1);
    assert.deepEqual(items.map(r=>r.label),labels);
    assert.equal(items[2].value,'private-value-931');
    for(const [i,item] of items.entries()){
      assert.equal(item.role,ios?'AX'+apple[i]:'android.widget.'+google[i]);
      assert.equal(item.enabled,i!==4||active);
      const {accessibility,bounds}=nodes[i];
      assert.deepEqual(accessibility,{role:roles[i],order:i,hasName:!!item.label,
        enabled:item.enabled,screenTitle:i===0,backTarget:false});
      const {x,y,width,height}=item.frame;
      const os=edges([x,y-(ios?62:128),width,height]).map(v=>v*(ios?3:1));
      for(const [j,value] of edges(bounds).entries()){
        const diff=Math.abs(value-os[j]);
        assert.ok(diff<=(ios?0.001:0.501),path+' '+i+' '+j+' '+diff);
        maxError=Math.max(maxError,diff);
      }
      checks++;
    }
  }
}
console.log(JSON.stringify({checks,maxError}));
