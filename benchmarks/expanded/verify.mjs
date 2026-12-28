import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../tools/css-reference/read-png-rgba.mjs';

const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const hex=/^[0-9a-f]{64}$/;
const apps=['views','fabric','lynx','spinon'];
const root=process.argv[2];
const png=decodeRgbaPng(readFileSync(new URL('../../assets/spinon-icon-192.png',import.meta.url)));
assert.deepEqual([png.width,png.height],[192,192]);

// 입력의 선형 반복과 독립적으로 2×2 행렬의 거듭제곱으로 결과를 구한다.
function answer(){
  const mod=1000003n;
  let a=17n,b=31n,value=7n;
  for(let count=2000000;count>0;count>>=1){
    if(count&1)value=(a*value+b)%mod;
    [a,b]=[a*a%mod,(a*b+b)%mod];
  }
  return String(value);
}
const titles=['Browse 2000','Page 2','Red 200','Notes','Score '+answer()];
function labels(page){
  const list=Array.from({length:8},(_,k)=>{
    if(page===3)return 'Chapter '+(k+1)+' opens with a small step.';
    const id=page>=2?10*(k+1):8*page+k+1;
    return 'Item '+id+(id%10===0?' red':' blue');
  });
  return [titles[page],'Next',...list];
}

function validate(data,platform,variant){
  const ios=platform==='ios';
  assert.equal(data.platform,platform);
  assert.equal(data.variant,variant);
  assert.equal(data.complete,true);
  assert.match(data.binary,hex);
  assert.match(data.pid,/^[1-9]\d*$/);
  if(variant==='spinon')assert.match(data.app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  else assert.equal(data.app,'dev.spinon.bench.'+variant);
  if(['fabric','lynx'].includes(variant))assert.match(data.bundle,hex);
  if(!ios)assert.match(data.observer,hex);
  assert.equal(data.scale,ios?3:2.625);
  assert.equal(data.steps.length,16);
  const duration=Date.parse(data.finishedAt)-Date.parse(data.startedAt);
  const unit=ios?1:data.scale;
  const top=ios?62:128;
  const textRole=ios?'AXStaticText':variant==='fabric'?'android.view.ViewGroup':
    variant==='lynx'?'android.view.View':'android.widget.TextView';
  let maxError=0;
  const timings=[];
  for(const [i,step] of data.steps.entries()){
    assert.match(step.png,hex);
    assert.deepEqual(step.nodes.map(n=>n.label),labels(i%5));
    if(!ios){
      assert.equal(step.exploration,true);
      assert.equal(step.applied,false);
    }
    for(const [n,node] of step.nodes.entries()){
      const button=n===1;
      assert.equal(node.enabled,true);
      assert.equal(node.role,button?(ios?'AXButton':'android.widget.Button'):textRole);
      if(!ios)assert.equal(node.click,button);
      const {x,y,width,height}=node.frame;
      const expected=[0,top+unit*(n<2?n*48:144+40*(n-2)),(button?120:320)*unit,(n<2?48:40)*unit];
      for(const [k,actual] of [x,y,width,height].entries()){
        maxError=Math.max(maxError,Math.abs(actual-expected[k])/unit);
        assert.ok(Number.isFinite(actual)&&maxError<=1,node.label+' 영역 '+maxError);
      }
    }
    if(!i){
      assert.equal(step.input,'start');
      continue;
    }
    const prev=data.steps[i-1].nodes;
    const {x,y,width,height}=prev[1].frame;
    const {name,tap,sentMs,observations}=step.input;
    assert.equal(name,'Next');
    assert.deepEqual(tap,[Math.round(x+width/2),Math.round(y+height/2)]);
    assert.ok(Number.isFinite(sentMs)&&sentMs>0&&observations.length>0);
    let last=sentMs;
    for(const [j,{title,elapsedMs}] of observations.entries()){
      assert.ok(Number.isFinite(elapsedMs)&&elapsedMs>=last);
      if(j===observations.length-1)assert.equal(title,titles[i%5]);
      else assert.ok(!title||title===prev[0].label);
      last=elapsedMs;
    }
    timings.push(last);
  }
  assert.ok(duration>=timings.reduce((sum,n)=>sum+n,0));
  return {maxError,timings};
}

// 영상의 불변 영역, PNG의 서로 다른 세 색과 각 글줄의 잉크를 실제 캡처에서 읽는다.
function screen(bytes,step,index,ios,shapes){
  assert.equal(sha(bytes),step.png);
  const image=decodeRgbaPng(bytes);
  assert.deepEqual([image.width,image.height],ios?[1206,2622]:[1080,2400]);
  const top=ios?186:128;
  const scale=ios?3:2.625;
  const pixel=(x,y)=>image.getPixel(Math.floor(x*scale),top+Math.floor(y*scale));
  function close(actual,expected){
    for(let c=0;c<4;c++)assert.ok(Math.abs(actual[c]-expected[c])<=3,actual+' / '+expected);
  }
  for(const [x,y] of [[12,12],[60,60],[108,108],[150,54],[180,174]]){
    close(pixel(x/4,96+y/4),png.getPixel(x,y));
  }
  close(pixel(114,53),[219,234,254,255]);
  const ink=[];
  for(let n=0;n<10;n++){
    const start=top+Math.round((n<2?48*n:144+40*(n-2))*scale);
    const width=Math.round(scale*(n===1?120:320)),height=Math.round(scale*(n<2?48:40));
    let count=0;
    const mask=Buffer.alloc(width*height);
    for(let y=0;y<height;y++)for(let x=0;x<width;x++){
      const [r,g,b,a]=image.getPixel(x,start+y);
      if(a===255&&Math.max(r,g,b)<120){count++;mask[y*width+x]=1;}
    }
    assert.ok(count>70&&count<mask.length/3,'글줄 '+n+' 잉크 '+count);
    ink.push(sha(mask));
  }
  const key=index%5;
  if(shapes.has(key))assert.deepEqual(ink,shapes.get(key));
  shapes.set(key,ink);
}

const masks=new Map();
function verifyRound(round){
  const results=[],lynx=new Set();
  for(const platform of ['android','ios']){
    const programs=new Set(),observers=new Set();
    for(const variant of apps){
      const load=name=>readFileSync(join(root,String(round),platform,variant,name));
      const data=JSON.parse(load('run.json'));
      const {maxError,timings}=validate(data,platform,variant);
      const shapes=masks.get(platform+variant)??new Map();
      masks.set(platform+variant,shapes);
      for(const [n,step] of data.steps.entries())screen(load(n+'.png'),step,n,platform==='ios',shapes);
      assert.equal(new Set([...shapes.values()].map(m=>m[0])).size,5);
      assert.equal(new Set([...shapes.values()].map(m=>m.slice(2).join())).size,4);
      for(const change of [
        steps=>steps.pop(),steps=>steps[2].nodes[2].label='Item 11 blue',
        steps=>steps[3].nodes[4].frame.height+=4,steps=>steps[1].nodes[1].enabled=false,
        steps=>steps[4].nodes[0].label='Score 7',steps=>steps[5].nodes.reverse(),
        steps=>steps[5].input.tap[0]++,steps=>steps[8].input.observations=[],
        steps=>steps[9].input.sentMs=-1,steps=>steps[10].input.observations[0].elapsedMs=0,
      ]){
        const bad=structuredClone(data);
        change(bad.steps);
        assert.throws(()=>validate(bad,platform,variant),assert.AssertionError);
      }
      programs.add(data.binary);
      if(variant==='lynx')lynx.add(data.bundle);
      if(platform==='android')observers.add(data.observer);
      const {app,pid,binary,bundle,observer,startedAt,finishedAt}=data;
      results.push({platform,variant,app,pid,binary,bundle,observer,startedAt,finishedAt,maxError,timings});
    }
    assert.equal(programs.size,4);
    if(platform==='android')assert.equal(observers.size,1);
  }
  assert.equal(lynx.size,1);
  return results;
}

function checkOrder(rounds){
  let finish=0;
  for(const [r,rows] of rounds.entries()){
    for(const platform of ['android','ios']){
      for(let k=0;k<apps.length;k++){
        const row=rows.find(row=>row.platform===platform&&row.variant===apps[(r+k)%apps.length]);
        assert.ok(Date.parse(row.startedAt)>=finish);
        finish=Date.parse(row.finishedAt);
      }
    }
  }
}
const rounds=[1,2,3].map(verifyRound);
checkOrder(rounds);
const reordered=structuredClone(rounds);
reordered[1][0].startedAt=reordered[1][1].startedAt;
assert.throws(()=>checkOrder(reordered),assert.AssertionError);

function summarize(runs){
  const {platform,variant,app,binary,bundle,observer}=runs[0];
  for(const row of runs){
    assert.deepEqual([row.platform,row.variant,row.app,row.binary,row.bundle,row.observer],
      [platform,variant,app,binary,bundle,observer]);
  }
  assert.equal(new Set(runs.map(r=>r.pid)).size,3);
  const byStep=Array.from({length:5},(_,i)=>{
    const samples=runs.map(({timings})=>[timings[i],timings[i+5],timings[i+10]]);
    const sorted=samples.flat().sort((a,b)=>a-b);
    assert.equal(sorted.length,9);
    return {to:titles[(i+1)%5],samples,medianMs:sorted[4],p95Ms:sorted[8]};
  });
  return {platform,variant,app,binary,bundle,observer,maxError:Math.max(...runs.map(r=>r.maxError)),byStep};
}
const summary=rounds[0].map((_,k)=>summarize(rounds.map(rows=>rows[k])));
for(const key of ['binary','pid','bundle','observer']){
  const runs=structuredClone(rounds.map(rows=>rows[1]));
  runs[1][key]=key==='pid'?runs[0].pid:'0'.repeat(64);
  assert.throws(()=>summarize(runs),assert.AssertionError);
}
console.log(JSON.stringify(summary,null,2));
