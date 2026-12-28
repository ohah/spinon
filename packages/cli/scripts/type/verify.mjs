import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const [root,platform]=process.argv.slice(2);
const systems=['web','android','ios'];
assert.ok(root&&(!platform||systems.includes(platform)));
const labels=['글자 검사','한글의표시 문단의길이','Abc 한글 café 東京','Abc 한글 café 東京','가한東京','مرحبا بكم','hello world','글😀a'];
const entry=name=>digest(readFileSync(new URL('../../examples/type/App.'+name,import.meta.url)));

// 안티앨리어싱된 글자의 가장자리를 제외하고 행·열의 범위를 찾는다.
function ink(pixels,filter) {
  let left=Infinity,right=-1,top=Infinity,bottom=-1,count=0;
  for(const [y,row] of pixels.entries())for(const [x,rgb] of row.entries()){
    if(!filter(...rgb))continue;
    left=Math.min(left,x);
    right=Math.max(right,x);
    top=Math.min(top,y);
    bottom=Math.max(bottom,y);
    count++;
  }
  return {left,right,top,bottom,count};
}
const red=(r,g,b)=>r>g+60&&r>b+60&&g<90;
const blue=(r,g,b)=>b>g+60&&b>r+60;
const dark=(r,g,b)=>r<145&&g<116&&b<100;
const yellow=(r,g,b)=>r>190&&g>140&&b<116;

function verify(bundler,platform) {
  const web=platform==='web',ios=platform==='ios';
  const scale=web?1:ios?3:2.625,origin=web?0:ios?186:128;
  const read=file=>readFileSync(join(root,bundler,platform,file));
  const json=file=>JSON.parse(read(file+'.json'));
  const build=json('build');
  assert.equal(build.bundler,bundler);
  assert.equal(build.platform,platform);
  assert.equal(build.entry,entry('jsx'));
  assert.equal(build.css,entry('css'));
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  let previous,geometry=0,axError=0;
  const steps=[];
  for(let stage=0;stage<4;stage++) {
    const wide=stage%2===1;
    const name='stage-'+stage;
    const {scene,rows,ranges}=json(name);
    const image=decodeRgbaPng(read(name+'.png'));
    const context=[bundler,platform,name].join(' ');
    assert.deepEqual([image.width,image.height],web?[360,640]:ios?[1206,2622]:[1080,2400]);
    assert.equal(scene.scale??1,scale);
    assert.equal(scene.platform,platform);
    assert.equal(scene.generation,1);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.deepEqual(scene.scroll,[0,0]);
    const nodes=scene.nodes.filter(n=>n.tag==='p'||n.tag==='button');
    const views=rows.filter(n=>web||['AXStaticText','AXButton','android.widget.TextView','android.widget.Button'].includes(n.role));
    assert.deepEqual(views.map(v=>v.label),[...labels,wide?'줄이기':'넓히기'],context);
    assert.deepEqual(nodes.map(n=>n.role),[...labels.map(()=>'paragraph'),'button']);
    assert.ok(views.at(-1).enabled);
    if(previous) {
      assert.equal(scene.pid,previous.pid);
      assert.equal(scene.app,previous.app);
      assert.ok(scene.revision>previous.revision);
      if(!web)assert.ok(scene.sceneKey.sequence>previous.sceneKey.sequence);
      const ids=s=>s.nodes.filter(n=>n.tag!=='#text').map(n=>[n.tag,n.node,n.parent]);
      assert.deepEqual(ids(scene),ids(previous));
    }
    const heights=[32,wide?32:64,32,32,32,32,32,48,56];
    const lines=[];
    let y=0;
    for(const [i,height] of heights.entries()){
      if(i===8)y+=8;
      const width=i===1?(wide?300:152):i===8?224:320;
      const frame=views[i].frame;
      const unit=ios?1:scale;
      const bounds=[frame.x/unit,frame.y/unit-origin/scale,frame.width/unit,frame.height/unit];
      for(const [j,expected] of [0,y,width,height].entries()){
        geometry=Math.max(geometry,Math.abs(nodes[i].bounds[j]/scale-expected));
        axError=Math.max(axError,Math.abs(bounds[j]-expected));
        assert.ok(geometry<0.51&&axError<0.51,[context,i,j,geometry,axError].join(' '));
      }
      if(i!==8)lines.push(Array.from({length:height*scale},(_,dy)=>
        Array.from({length:Math.floor(width*scale)},(_,x)=>image.getPixel(x,origin+y*scale+dy))));
      y+=height;
    }
    // 픽셀을 원점 기준으로 비교한다. 같은 누락 기호를 반복해서 그리면 통과할 수 없다.
    assert.ok(ink(lines[2],dark).count>80);
    const hash=line=>digest(Buffer.from(line.flat(2)));
    assert.equal(hash(lines[2]),hash(lines[3]),context);
    const samples=[0,1,2,3].map(i=>lines[4].map(row=>row.slice(i*40*scale,(i+1)*40*scale)));
    assert.ok(samples.every(s=>ink(s,dark).count>14));
    assert.equal(new Set(samples.map(hash)).size,4);
    const pair=i=>{
      const a=ink(lines[i],red),b=ink(lines[i],blue);
      assert.ok(a.count>10&&b.count>10,context+' '+i);
      return [a,b];
    };
    const [first,second]=pair(1);
    assert.ok(first.bottom<32*scale);
    if(wide)assert.ok(first.right<second.left);
    else assert.ok(second.top>=32*scale&&second.left<6*scale);
    for(const i of [5,6]) {
      const [a,b]=pair(i);
      const [left,right]=i===5?[b,a]:[a,b];
      assert.ok(left.right<right.left,context+' '+i);
      assert.ok(wide?right.right>=314*scale:left.left<6*scale,context+' '+i);
    }
    const [before,after]=pair(7);
    const face=ink(lines[7],yellow);
    assert.ok(face.count>100*scale*scale&&before.left<5*scale&&after.left>face.right,context+' 이모지 '+face.count);
    assert.ok(face.left>=20*scale&&face.right-face.left>16*scale);
    const middle=lines[7].map(row=>row.slice(face.left,face.right+1));
    assert.ok(ink(middle,dark).count>=3);
    if(web) {
      assert.deepEqual(ranges.map(r=>r.dir),labels.map((_,i)=>wide&&[5,6].includes(i)?'rtl':'ltr'));
      const texts=i=>ranges[i].texts;
      assert.equal(texts(1)[1].y-texts(1)[0].y,wide?0:32);
      assert.ok(texts(5)[0].left>texts(5)[1].right);
      assert.ok(texts(6)[1].left>texts(6)[0].right);
      assert.deepEqual(texts(4).map(t=>t.x),[0,40,80,120]);
    }
    steps.push({height:heights[1],yellow:face.count});
    previous=scene;
  }
  return {bundler,platform,boxes:36,geometry,axError,steps};
}

for(const b of ['vite','rspack'])for(const p of (platform?[platform]:systems)){
  console.log(JSON.stringify(verify(b,p)));
}
