// 보존한 OS 트리와 제출 장면으로 입력 위치와 실행 순서를 다시 계산한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';

const root=resolve(process.argv[2]);
const read=file=>JSON.parse(readFileSync(file));
const near=(a,b)=>assert.ok(Math.abs(a-b)<2,a+' / '+b);
const stages=['initial','first','wide','second','resumed','third','portrait','fourth'];
const sum=[0,1,1,2,2,3,3,4];
const apps=new Set();
const checkPng=file=>{
  const bytes=readFileSync(file);
  assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  return [bytes.readUInt32BE(16),bytes.readUInt32BE(20)];
};
for(const bundler of ['vite','rspack']) {
  const web=join(root,bundler,'web');
  const browser=read(join(web,'result.json'));
  assert.equal(browser.bundler,bundler);
  assert.equal(browser.steps.length,3);
  for(const [i,s] of browser.steps.entries()){
    const width=i===1?600:599;
    assert.equal(s.labels[1],browser.steps[0].labels[1]);
    assert.equal(s.labels.at(-1),'입력 '+Array(3).fill(i+1).join(' '));
    assert.equal(s.color,i===1?'rgb(5, 122, 66)':'rgb(36, 79, 202)');
    assert.equal(s.media,i===1);
    assert.deepEqual(s.viewport,[width,420]);
    assert.deepEqual(checkPng(join(web,'step-'+(i+1)+'.png')),s.viewport.map(v=>v*s.scale));
    assert.deepEqual([s.bounds.x,s.bounds.y,s.bounds.width,s.bounds.height],[24,204,width-48,i===1?56:48]);
  }
  for(const platform of ['android','ios']) {
    const path=join(root,bundler,platform);
    const {steps,events,...meta}=read(join(path,'result.json'));
    assert.deepEqual(meta,{bundler,platform});
    assert.deepEqual(steps.map(s=>s.stage),stages);
    assert.equal(events.filter(e=>e.type==='ready').length,1);
    assert.ok(events.every(e=>e.generation===1&&!e.type.endsWith('-error')));
    let owner;
    for(const [i,s] of steps.entries()){
      const {scene,rows}=read(join(path,s.stage+'.json'));
      const horizontal=i>=2&&i<=5;
      const apple=platform==='ios';
      const unit=apple?s.scale:1;
      const {width,height}=rows[0].frame;
      const pixels=checkPng(join(path,s.stage+'.png'));
      if(horizontal&&apple) pixels.reverse();
      near(pixels[0],width*unit);
      near(pixels[1],height*unit);
      assert.equal(width>height,horizontal);
      assert.equal(scene.source,'gpu-submit');
      assert.equal(scene.generation,1);
      if(!i){
        owner=scene.app;
        assert.ok(owner&&!apps.has(owner));
        apps.add(owner);
      }
      assert.equal(scene.app,owner);
      for(const key of ['pid','generation','node','label','scale']) assert.equal(s[key],steps[0][key]);
      for(const key of ['pid','generation','document','render','revision','frame','scale','viewport']) {
        assert.deepEqual(scene[key],s[key]);
      }
      assert.ok(!i||s.frame>steps[i-1].frame&&s.revision>steps[i-1].revision);
      const labels=rows.map(r=>r.label);
      for(const label of [s.label,'활성 '+s.pauses,'여백 '+s.area.join(' '),'입력 '+Array(3).fill(sum[i]).join(' ')]) {
        assert.equal(labels.filter(l=>l===label).length,1,label);
      }
      assert.equal(s.pauses,i<4?0:1);
      const [top,right,bottom,left]=s.area;
      near((s.viewport[0]+left+right)*s.scale,pixels[0]);
      near((s.viewport[1]+top+bottom)*s.scale,pixels[1]);
      const nodes=scene.nodes.filter(n=>n.tag==='button');
      assert.equal(nodes.length,1);
      const [button]=nodes;
      assert.equal(button.node,s.node);
      assert.equal(button.disabled,false);
      assert.deepEqual(button.bounds,s.bounds);
      assert.deepEqual(button.background.map(n=>Math.round(n*255)),s.color);
      assert.deepEqual(s.color,horizontal?[5,122,66,255]:[36,79,202,255]);
      const [x,y,w,h]=s.bounds;
      for(const [value,css] of [[x,24],[y,204],[w,s.viewport[0]-48],[h,horizontal?56:48]]) near(value,css*s.scale);
      const controls=rows.filter(r=>r.role===(apple?'AXButton':'android.widget.Button'));
      assert.equal(controls.length,1);
      assert.ok(controls[0].enabled&&controls[0].label==='증가');
      const b=controls[0].frame;
      assert.deepEqual(s.center,[b.x+b.width/2,b.y+b.height/2].map(Math.round));
      near(b.width*unit,w);
      near(b.height*unit,h);
      near(b.x*unit,left*s.scale+x);
      near(b.y*unit,top*s.scale+y);
    }
    assert.deepEqual(steps.at(-1).viewport,steps[0].viewport);
    console.log(bundler,platform,steps.length,'단계 확인');
  }
}
console.log('모바일 32단계, Chrome 6단계 확인');
