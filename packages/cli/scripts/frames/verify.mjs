import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const root=process.argv[2],actions=['start','top','again','add','end','clamp','back','stop','add'];
const source=ext=>digest(readFileSync(new URL('../../examples/frames/App.'+ext,import.meta.url)));
const same=[1,2,5,7],moves=[1,2,4,5,6,7];

function verify(mode,bundler,platform) {
  const web=platform==='web',apple=platform==='ios',stepped=mode==='step';
  const scale=web?1:apple?3:2.625,origin=web?0:apple?186:128;
  const dir=join(root,mode,bundler,platform);
  const read=file=>readFileSync(join(dir,file));
  const json=file=>JSON.parse(read(file+'.json'));
  const build=json('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.entry,source('jsx'));
  assert.equal(build.css,source('css'));
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  let old,count=0;
  const frames=[],positions=[];
  for(const [i,action] of actions.entries()){
    const file='stage-'+i;
    const {scene,rows,action:step,stepped:control}=json(file);
    const context=[mode,bundler,platform,i].join(' ');
    assert.equal(control??false,stepped);
    assert.equal(action,step);
    assert.equal(scene.platform,platform);
    assert.equal(scene.scale??1,scale);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.generation,1);
    assert.ok(Number.isSafeInteger(scene.frame)&&scene.frame>0);
    if(action==='add')count+=3;
    const end=[4,5].includes(i);
    const labels=['화면 검사','세 번 더하기','합계 '+count,'두 배 '+count*2];
    const last=['마지막 줄'];
    assert.deepEqual(rows.map(r=>r.label).filter(t=>t&&t!=='스피논'),
      web?[...labels,...last]:end?last:labels,context);
    const [x,y]=scene.scroll;
    positions.push(y);
    assert.equal(x,0);
    const limit=Math.round((1060-scene.viewport[1])*scale);
    // 연속 입력의 마지막 역방향 이동은 끝점과 따로 기록한다.
    const allowance=!web&&!apple&&!stepped&&end?1:0;
    assert.ok(Math.abs(y-(end?limit:0))<=allowance,context+' '+y);
    assert.ok(y>=0&&y<=limit);
    const boxes=scene.nodes.filter(n=>n.tag!=='#text');
    assert.deepEqual(boxes.map(n=>n.tag),['main','div','p','button','p','p','div','p']);
    assert.deepEqual(boxes.map(n=>n.bounds[1]),[0,0,0,48,112,160,208,1012].map(n=>n*scale-y));
    const image=decodeRgbaPng(read(file+'.png'));
    const sample=(x,y)=>image.getPixel(Math.round(x*scale),origin+Math.round(y*scale)).slice(0,3);
    assert.deepEqual(sample(15,70),end?[237,240,244]:count===3?[8,115,103]:[32,62,147],context);
    if(!end)assert.deepEqual(sample(60,240),[237,240,244]);
    const delta=old?scene.frame-old.frame:0;
    frames.push(delta);
    if(old) {
      assert.equal(scene.pid,old.pid);
      assert.equal(scene.app,old.app);
      assert.ok(delta>=0);
      assert.deepEqual(boxes.map(n=>n.node),old.nodes.filter(n=>n.tag!=='#text').map(n=>n.node));
      if(!web){
        for(const [now,before] of [[scene.document,old.document],[scene.sceneKey.sequence,old.sceneKey.sequence]]){
          assert.equal(now-before,action==='add'?1:0,context);
        }
        if(action==='add')assert.equal(delta,1,context);
        if([4,6].includes(i))assert.ok(stepped?delta===1:delta>0,context);
        if(same.includes(i)){
          if(mode==='before')assert.ok(delta>0);
          else if(apple||stepped)assert.equal(delta,0,context);
        }
      }
      if(!delta){
        assert.deepEqual(scene,old);
        assert.equal(positions[i],positions[i-1]);
      }
    }
    old=scene;
  }
  const summary={mode,bundler,platform,positions,frames};
  if(mode==='trace')summary.input=verifyTrace(read('trace.txt').toString(),positions,frames);
  return summary;
}

// 별도 진단 앱에서는 연속 입력 하나마다 앱이 받은 이동량·좌표와 예약 결과를 대조한다.
function verifyTrace(text,positions,frames){
  const lines=text.trim().split('\n'),groups=[];
  assert.ok(lines.length>0&&lines.length%2===0);
  let y=0;
  for(let i=0;i<lines.length;i+=2){
    assert.match(lines[i],/^move [01] -?\d+ \d+ \d+$/);
    assert.match(lines[i+1],/^reserve [01]$/);
    const [start,dy,before,after]=lines[i].split(' ').slice(1).map(Number);
    if(start)groups.push({moves:0,submitted:0,skipped:0,end:0});
    const group=groups.at(-1);
    assert.equal(y,before);
    assert.equal(after,Math.max(0,Math.min(574,before+dy)));
    const skip=lines[i+1]==='reserve 1';
    assert.equal(skip,after===before);
    group.moves++;
    if(skip)group.skipped++;
    else group.submitted++;
    group.end=y=after;
  }
  assert.equal(groups.length,moves.length);
  for(const [j,i] of moves.entries()){
    assert.equal(groups[j].end,positions[i]);
    assert.equal(groups[j].submitted,frames[i]);
  }
  return groups;
}

for(const [mode,bundlers,systems] of [
  ['before',['vite'],['web','ios','android']],
  ['after',['vite','rspack'],['web','ios','android']],
  ['trace',['vite'],['android']],
  ['step',['vite','rspack'],['android']],
]){
  for(const bundler of bundlers)for(const system of systems)console.log(JSON.stringify(verify(mode,bundler,system)));
}
