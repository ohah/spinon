// 앱의 상태 계산을 불러오지 않고 고정한 화면 목록과 OS 좌표를 확인한다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../tools/css-reference/read-png-rgba.mjs';

const expected=[0,0,1,2,3,3,2,1,0,0,1,0];
const names=['views','fabric','lynx','spinon'];
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const hex=/^[a-f0-9]{64}$/;

function checkTree(screen,count,ios,action=false){
  const labels=['Count '+count,'Add','Remove',...['Item 1','Item 2','Item 3'].slice(0,count)];
  assert.deepEqual(screen.nodes.map(n=>n.label),labels);
  if(!ios){
    assert.equal(screen.exploration,true);
    assert.equal(screen.applied,action);
  }
  const unit=ios?1:2.625;
  const y0=ios?62:128;
  let error=0;
  for(const [i,node] of screen.nodes.entries()){
    assert.equal(node.enabled,true);
    const button=i===1||i===2;
    if(button)assert.equal(node.role,ios?'AXButton':'android.widget.Button');
    else assert.ok((ios?['AXStaticText']:['android.widget.TextView','android.view.ViewGroup','android.view.View']).includes(node.role));
    if(!ios)assert.equal(node.click,button);
    const {x,y,width,height}=node.frame;
    const bounds=[i===2?120*unit:0,y0+48*unit*(button?1:i===0?0:i-1),120*unit,48*unit];
    for(const [i,n] of [x,y,width,height].entries()){
      assert.ok(Number.isFinite(n));
      error=Math.max(error,Math.abs(n-bounds[i])/unit);
    }
    assert.ok(error<=1,node.label+' 영역 오차 '+error);
  }
  return error;
}

function checkInputs(data,platform,variant){
  assert.equal(data.platform,platform);
  assert.equal(data.variant,variant);
  if(variant==='spinon')assert.match(data.app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  else assert.equal(data.app,'dev.spinon.bench.'+variant);
  const ios=platform==='ios';
  assert.equal(data.scale,ios?3:2.625);
  assert.match(data.pid,/^[1-9]\d*$/);
  assert.match(data.binary,hex);
  if(['fabric','lynx'].includes(variant))assert.match(data.bundle,hex);
  else assert.equal(data.bundle,undefined);
  if(!ios)assert.match(data.observer,hex);
  assert.equal(data.complete,true);
  assert.equal(data.steps.length,ios?10:12);
  let error=0;
  for(const [i,entry] of data.steps.entries()){
    const {input}=entry;
    if(i===0)assert.equal(input,'start');
    else if(i<10){
      const add=i>=2&&i<=5;
      const {x,y,width,height}=data.steps[i-1].nodes[add?1:2].frame;
      assert.deepEqual(input,{name:add?'Add':'Remove',tap:[Math.round(x+width/2),Math.round(y+height/2)]});
    }else{
      assert.equal(input.action,i===10?'Add':'Remove');
      error=Math.max(error,checkTree(input.before,expected[i-1],false,true));
    }
    error=Math.max(error,checkTree(entry,expected[i],ios));
  }
  return error;
}

// 비교하는 앱 안에서 같은 숫자가 다시 보이면 그려진 글자의 모양도 같아야 한다.
// 글꼴·앤티앨리어싱이 다른 두 구현 사이의 픽셀 일치를 요구하지 않는다.
function checkScreen(png,index,ios,shapes){
  const image=decodeRgbaPng(png);
  assert.deepEqual([image.width,image.height],ios?[1206,2622]:[1080,2400]);
  const xStep=ios?360:315,yStep=ios?144:126,top=ios?186:128;
  for(let row=0;row<5;row++){
    for(let col=0;col<(row===1?2:1);col++){
      const start=top+yStep*row;
      const left=col*xStep;
      const background=image.getPixel(left+xStep-8,start+8);
      const rgb=row===1?[219,234,254]:[255,255,255];
      for(let c=0;c<3;c++)assert.ok(Math.abs(background[c]-rgb[c])<=2,'배경 '+background);
      const mask=Buffer.alloc(xStep*yStep);
      let ink=0;
      for(let dy=0;dy<yStep;dy++){
        for(let dx=0;dx<xStep;dx++){
          const [r,g,b,a]=image.getPixel(left+dx,start+dy);
          if(a===255&&Math.max(r,g,b)<120){ink++;mask[dy*xStep+dx]=1;}
        }
      }
      if(row>=2&&row>expected[index]+1){
        assert.equal(ink,0,'삭제한 행의 흔적');
        continue;
      }
      assert.ok(ink>60&&ink<mask.length/3,'글자 표본 '+ink);
      const key=row===0?'Count '+expected[index]:row===1?['Add','Remove'][col]:'Item '+(row-1);
      const digest=sha(mask);
      if(shapes.has(key))assert.equal(digest,shapes.get(key),key+' 반복');
      shapes.set(key,digest);
    }
  }
}

const [dir]=process.argv.slice(2);
assert.ok(dir,'기록 디렉터리가 필요합니다.');
const summary=[];
const lynxBundles=new Set();
for(const platform of ['android','ios']){
  const binaries=new Set(),observers=new Set();
  for(const variant of names){
    const load=name=>readFileSync(join(dir,platform,variant,name));
    const data=JSON.parse(load('run.json'));
    const maxError=checkInputs(data,platform,variant);
    binaries.add(data.binary);
    if(variant==='lynx')lynxBundles.add(data.bundle);
    if(data.observer)observers.add(data.observer);
    const shapes=new Map();
    for(const [index,entry] of data.steps.entries()){
      const png=load(index+'.png');
      assert.equal(sha(png),entry.png);
      checkScreen(png,index,platform==='ios',shapes);
    }
    assert.equal(shapes.size,9);
    assert.equal(new Set(shapes.values()).size,9);
    for(const corrupt of [
      s=>s.pop(),s=>s[4].nodes.reverse(),s=>s[1].nodes[1].frame.width+=4,
      s=>s[3].input.tap[1]++,s=>s[3].nodes[2].enabled=false,s=>s[9].nodes.push(s[8].nodes[1]),
      s=>s[4].nodes[1].role='group',s=>s[6].nodes[0].label='Count 3',
      ...platform==='android'?[s=>s[1].exploration=false,s=>s[10].input.before.applied=false]:[],
    ]){
      const altered=structuredClone(data);
      corrupt(altered.steps);
      assert.throws(()=>checkInputs(altered,platform,variant),assert.AssertionError);
    }
    summary.push({platform,variant,steps:data.steps.length,maxError,shapes:shapes.size});
  }
  assert.equal(binaries.size,4);
  assert.equal(observers.size,platform==='ios'?0:1);
}
assert.equal(lynxBundles.size,1);
console.log(JSON.stringify(summary,null,2));
