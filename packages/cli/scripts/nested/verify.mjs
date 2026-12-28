import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const root=process.argv[2];
const input=file=>digest(readFileSync(new URL('../../examples/nested/App.'+file,import.meta.url)));
const names=['start','changed','first','partial','partial-first','partial-last','inner','last','outer'];
const tags=['main','div','button','p','div','div','button','div','button','div','p'];
const boxes=scene=>scene.nodes.filter(n=>n.tag!=='#text');
const inner=scene=>116-(boxes(scene)[6].bounds[1]+scene.scroll[1])/(scene.scale??1);

function verify(bundler,platform){
  const web=platform==='web',ios=platform==='ios';
  const scale=web?1:ios?3:2.625,origin=web?0:ios?186:128;
  const dir=join(root,bundler,platform);
  const read=f=>readFileSync(join(dir,f));
  const json=f=>JSON.parse(read(f+'.json'));
  const build=json('build');
  assert.equal(build.css,input('css'));
  assert.equal(build.entry,input('jsx'));
  assert.equal(build.bundler,bundler);
  assert.equal(build.platform,platform);
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  const start=json('start').scene,changed=json('changed').scene;
  const old=boxes(start)[5].node,fresh=boxes(changed)[5].node;
  assert.notEqual(old,fresh);
  const [width,height]=start.viewport;
  const limit=Math.round((960-height)*scale);
  assert.equal(limit,web?320:ios?546:311);
  const same=s=>{
    assert.equal(s.platform,platform);
    assert.equal(s.generation,1);
    assert.equal(s.pid,start.pid);
    assert.equal(s.app,start.app);
    assert.equal(s.source,web?'dom':'gpu-submit');
    assert.deepEqual(s.viewport,start.viewport);
    assert.equal(s.scale??1,scale);
    assert.deepEqual(boxes(s).map(n=>n.tag),tags);
  };
  const motion=json('motion');
  let previousPhase=0;
  let max=0,frame=start.frame;
  for(const s of motion){
    same(s);
    assert.ok(s.frame>frame&&s.frame<=changed.frame);
    frame=s.frame;
    assert.deepEqual(s.scroll,[0,0]);
    const rows=boxes(s);
    const phase=(rows[4].bounds[2]/scale-40)/60;
    assert.ok(phase===previousPhase||phase===previousPhase+1);
    previousPhase=phase;
    assert.equal(rows[5].node,phase===4?fresh:old);
    const y=inner(s);
    if(phase===4)assert.equal(y,0);
    else{
      assert.ok(y>=max&&y<=96);
      max=y;
    }
  }
  assert.equal(previousPhase,4);
  assert.ok(max>0);
  const partial=inner(json('partial').scene);
  assert.ok(ios?partial>32&&partial<64:partial===48);
  let points=0,maxError=0,edges=0;
  frame=0;
  for(const [i,name] of names.entries()){
    const {rows,scene:s}=json(name);
    const context=[bundler,platform,name].join(' ');
    same(s);
    const tree=boxes(s);
    const page=i===8?limit:0;
    const local=i<3?0:i<6?partial:96;
    const count=[0,0,1,1,2,12,12,22,22][i];
    const phase=i?4:0;
    assert.deepEqual(s.scroll,[0,page],context);
    assert.ok(s.frame>frame,context);
    frame=s.frame;
    assert.deepEqual(tree.map(n=>n.node),boxes(i?changed:start).map(n=>n.node));
    assert.equal(inner(s),local,context);
    const full=[0,width,960];
    const rects=[full,full,[0,320,64],[64,width,40],[104,40+phase*60,12],
      [116,320,320],[116-local,320,64],[180-local,320,288],[468-local,320,64],
      [436,width,484],[920,width,40]];
    for(const [j,[y,w,h]] of rects.entries()){
      const bounds=[0,y*scale-page,w*scale,h*scale];
      assert.ok(tree[j].bounds.every((v,k)=>Math.abs(bounds[k]-v)<0.01),context+' '+j);
    }
    const labels=['교체 시작','진행 '+phase+' 호출 '+count,'처음','끝','문서 끝'];
    const expected=[];
    for(const [index,j] of [2,3,6,8,10].entries()){
      const [y,w,h]=rects[j];
      const clipped=j===6||j===8;
      const top=web?y:Math.max(page/scale,y,clipped?116:0);
      const bottom=web?y+h:Math.min(height+page/scale,y+h,clipped?436:960);
      if(bottom<=top)continue;
      const label=labels[index];
      expected.push(label);
      const row=rows.find(r=>r.label===label);
      assert.ok(row,context+' '+label);
      if(j!==3&&j!==10){
        assert.ok(web?row.tag==='button':row.role.endsWith('Button')&&row.enabled);
      }
      const f=row.frame;
      const bounds=[0,origin+top*scale-page,w*scale,origin+bottom*scale-page];
      for(const [k,v] of [f.x,f.y,f.x+f.width,f.y+f.height].entries()){
        const delta=Math.abs(v*(ios?scale:1)-bounds[k]);
        assert.ok(delta<=1.001,context+' '+label+' '+k+' '+delta);
        edges++;
        maxError=Math.max(maxError,delta);
      }
    }
    assert.deepEqual(rows.map(r=>r.label).filter(t=>t&&t!=='스피논'),expected,context);
    const image=decodeRgbaPng(read(name+'.png'));
    function pixel(y,rgb){
      const v=Math.floor(y*scale-page);
      if(v<0||v>=Math.round(height*scale))return;
      const actual=image.getPixel(Math.round(20*scale),v+origin);
      assert.deepEqual(actual,[...Buffer.from(rgb,'hex'),255],context+' '+y);
      points++;
    }
    pixel(32,'203e93');
    pixel(110,'ef9826');
    pixel(242,'ecf2fa');
    pixel(452,'f0faf1');
    if(local<64)pixel((116+180-local)/2,'087367');
    if(local>32)pixel((436+468-local)/2,'9f367c');
    if(local===96)pixel(124,'ecf2fa');
    if(local===0)pixel(430,'ecf2fa');
  }
  console.log(JSON.stringify({bundler,platform,samples:motion.length,max,partial,limit,edges,maxError,points}));
}

for(const bundler of ['vite','rspack'])for(const p of ['web','ios','android'])verify(bundler,p);
