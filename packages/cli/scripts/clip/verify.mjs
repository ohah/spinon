import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const root=process.argv[2];
const source=ext=>digest(readFileSync(new URL('../../examples/clip/App.'+ext,import.meta.url)));
const positions=[[48,144],[120,144],[120,208],[160,208],[168,208],[8,144],
  [48,208],[48,240],[48,248],[48,176],[48,128],[48,128]];
const geometry=([x,y])=>{
  const left=Math.max(48,x),top=Math.max(144,y);
  const w=Math.min(160,x+80)-left,h=Math.min(240,y+64)-top;
  return w<0||h<0?[0,0,x,y,0,0,0,0]:[1,w*h*100/5120,x,y,left,top,w,h];
};

function verify(bundler,platform,before=false){
  const dir=before?join(root,'before',platform):join(root,bundler,platform);
  const read=f=>readFileSync(join(dir,f));
  const json=f=>JSON.parse(read(f+'.json'));
  const web=platform==='web',ios=platform==='ios',scale=web?1:ios?3:2.625;
  const origin=web?0:ios?186:128;
  const build=json('build');
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.css,before?digest(readFileSync(join(root,'before','App.css'))):source('css'));
  assert.equal(build.entry,before?digest(readFileSync(join(root,'before','App.jsx'))):source('jsx'));
  let prior,pixels=0,errors=0;
  const notifications=[];
  for(let i=0;i<(before?11:12);i++){
    const name='stage-'+i,context=[bundler,platform,name].join(' ');
    const {scene,rows}=json(name);
    assert.equal(scene.generation,1);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.scale??1,scale);
    assert.deepEqual(scene.scroll,[0,0]);
    const items=scene.nodes.filter(n=>n.tag==='div');
    assert.equal(items.length,7);
    if(prior){
      assert.ok(scene.frame>=prior.frame);
      assert.equal(scene.app,prior.app);
      assert.equal(scene.pid,prior.pid);
      assert.deepEqual(items.map(n=>n.node),prior.nodes.filter(n=>n.tag==='div').map(n=>n.node));
    }
    prior=scene;
    const [x,y]=positions[i];
    for(const [id,bounds] of [[1,[0,112,160,128]],[3,[48,144,128,112]],[5,[x,y,80,64]]]){
      assert.deepEqual(items[id].bounds,bounds.map(v=>v*scale),context);
    }
    const labels=rows.map(r=>r.label).filter(t=>t&&t!=='스피논');
    assert.deepEqual(labels.slice(0,2),['영역 검사','단계 '+Math.min(i,9)+' 크기 1']);
    assert.equal(labels.length,3);
    const values=labels[2].split(' ').map(Number);
    assert.equal(values.length,9);
    assert.ok(values.every(Number.isFinite));
    const index=i<6?i+1:i;
    const pos=i===6?positions[5]:positions[i];
    if(before&&!web){
      assert.deepEqual(values,[1,...geometry(positions[0])]);
      if(JSON.stringify(values)!==JSON.stringify([index,...geometry(pos)]))errors++;
    }else if(i===10&&!before&&ios){
      // 드래그 중 87.5% 아래로 내려간 첫 콜백의 사각형을 검사한다.
      assert.equal(values[0],10);
      assert.ok(values[2]>=75&&values[2]<87.5);
      const reportedY=values[4];
      assert.ok(reportedY>=128&&reportedY<136);
      const expected=geometry([48,reportedY]);
      assert.ok(values.slice(1).every((v,k)=>Math.abs(v-expected[k])<0.0001));
    }else {
      const target=i===10&&!before&&web?[48,134]:pos;
      assert.deepEqual(values,[index,...geometry(target)],context);
    }
    notifications.push(values[2]);
    const png=decodeRgbaPng(read(name+'.png'));
    for(let u=4;u<184;u+=8)for(let v=116;v<256;v+=8){
      const inside=u<160&&v<240;
      const inner=inside&&u>=48&&v>=144;
      const target=inner&&u>=x&&u<x+80&&v>=y&&v<y+64;
      const color=target?'087367ff':inner?'efd6e4ff':inside?'e3f0feff':'ffffffff';
      const actual=png.getPixel(Math.floor(u*scale),origin+Math.floor(v*scale));
      assert.deepEqual(actual,[...Buffer.from(color,'hex')],context+' '+u+' '+v);
      pixels++;
    }
  }
  if(before&&!web)assert.equal(errors,10);
  return {before,bundler,platform,notifications,errors,pixels};
}
for(const before of [true,false])for(const b of before?['vite']:['vite','rspack']){
  for(const p of ['web','ios','android'])console.log(JSON.stringify(verify(b,p,before)));
}
