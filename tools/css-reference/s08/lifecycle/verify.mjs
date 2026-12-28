import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {decodeRgbaPng} from '../../read-png-rgba.mjs';

const dir=resolve(process.argv[2]);
const css=new URL('../../../../spec/internal/evidence/s08-block-2026-12-28/',import.meta.url);
const digest=data=>createHash('sha256').update(data).digest('hex');
const counts=[1,2];
function steps(ios,scale){
  const attach=[...ios?['prepare 0']:[],'attach 0',...ios?['configure 0']:[],'invalidSize -1'];
  const draw=['superseded -12',...ios?['request 0']:[],'draw 0','duplicate -12','result 0','ok'];
  const start=['scale '+scale,'host 0',...attach,'environment 0','eval 0','replaced 0 1 1',
    'current 0 1 2',...draw.slice(0,-1),'held 0 1 3','ok'];
  const away=[...start,'detach 0','detached -11 0 0'];
  const resumed=[...away,...attach,'unpublished -12 0 0','environment 0','beforeResize 0 2 4',
    'previous -12','resize 0','resized -12','invalidated -12 0 0','republish 0',
    'replaced 0 3 5','current 0 3 6','delayed -12',...draw];
  const copy=ios?[]:['pixelCopy 0'];
  return [[...start,...copy],away,[...resumed,...copy]];
}
function parse(src){
  const [pid,events,...lines]=src.trimEnd().split('\n');
  assert.match(pid,/^pid [1-9]\d*$/);
  assert.equal(lines.pop(),'done');
  return {pid,events,lines};
}
function verify(platform,scale,stages,files){
  const ios=platform==='ios';
  const plan=steps(ios,scale);
  const expected=ios?['launch active attach','inactive background detach','foreground active attach']:
    ['create resume surfaceCreated surfaceChanged','pause surfaceDestroyed','resume surfaceCreated surfaceChanged'];
  const baseline=readFileSync(new URL(platform+'/'+scale+'.txt',css),'utf8');
  const oracle=JSON.parse(baseline.match(/^result 0 (.*)$/m)[1]);
  const samples=[[10,5,96,165,250],[10,20,51,102,255],[10,40,225,29,72],
    [10,60,249,115,22],[150,60,16,24,39],[10,75,34,197,94]].map(([x,y,...rgb])=>
    ({x:Math.floor((x+.5)*scale),y:Math.floor((y+.5)*scale),rgba:[...rgb,255]}));
  const hashes=[];
  for(const [i,{pid,events,lines}] of stages.entries()){
    assert.equal(pid,stages[0].pid);
    assert.equal(events,'events '+expected.slice(0,i+1).join(' '));
    assert.equal(lines.length,plan[i].length);
    for(const [j,prefix] of plan[i].entries()){
      const value=lines[j];
      if(/^(?:scale|held|current|replaced|detached|unpublished|invalidated|beforeResize|ok)\b/.test(prefix)){
        assert.equal(value,prefix);
      }else assert.ok(value.startsWith(prefix+' '),prefix);
    }
    if(i>0){
      const previous=stages[i-1].lines.filter(l=>!l.startsWith('pixelCopy'));
      assert.deepEqual(lines.slice(0,previous.length),previous);
    }
    if(i===1)continue;
    const last=key=>lines.findLast(l=>l.startsWith(key+' '));
    const state=JSON.parse(last('result').slice('result 0 '.length));
    assert.deepEqual(state,{...oracle,sequence:i===0?2:5,environment:0});
    const draw=last('draw');
    assert.match(draw,/^draw 0 presented boxes=7 environment_revision=0 document_revision=36 render_tree_revision=9 style_revision=0 /);
    assert.ok(draw.includes(' generation=1 viewport_css_px=320x240 surface_texture='+320*scale+'x'+240*scale+' '));
    assert.match(last('attach'),ios?/backend=Metal .*format=Bgra8Unorm /:/backend=(Gl|Vulkan) .*format=Rgba8Unorm /);
    let actual;
    if(ios){
      actual=JSON.parse(draw.match(/surface_pixel_samples_json=(\[.*\])/)[1]);
      hashes.push(digest(JSON.stringify(actual)));
    }else{
      assert.match(last('pixelCopy'),/^pixelCopy 0 sRGB /);
      const data=files[i===0?0:1],png=decodeRgbaPng(data);
      assert.deepEqual([png.width,png.height],[320*scale,240*scale]);
      actual=samples.map(({x,y})=>({x,y,rgba:png.getPixel(x,y)}));
      hashes.push(digest(data));
    }
    assert.deepEqual(actual,samples);
  }
  assert.equal(hashes[0],hashes[1]);
  return hashes[0];
}

for(const platform of ['android','ios']){
  const prior=readFileSync(join(dir,'before',platform+'.txt'),'utf8');
  assert.match(prior,/^unpublished 0 2 4$/m);
  for(const n of counts){
    const path=join(dir,platform,String(n));
    const stages=['stage0','away','stage1'].map(key=>parse(readFileSync(join(path,key+'.txt'),'utf8')));
    const images=platform==='ios'?[]:[0,1].map(i=>readFileSync(join(path,'stage'+i+'.png')));
    const hash=verify(platform,n,stages,images);
    const changed=[rows=>rows[2].pid='pid 0',rows=>rows.splice(1,1,{...rows[0]}),
      ...[['unpublished -12','unpublished 0'],['current 0 3 6','current 0 2 4'],
         ['previous -12','previous 0'],['duplicate -12','duplicate 0'],
         ['"document":36','"document":37'],['"sequence":5','"sequence":2']].map(([a,b])=>
        rows=>{rows[2].lines=rows[2].lines.map(line=>line.replace(a,b));})];
    for(const mutate of changed){
      const clone=structuredClone(stages);
      mutate(clone);
      assert.throws(()=>verify(platform,n,clone,images),{name:'AssertionError'});
    }
    console.log(JSON.stringify({platform,dpr:n,frames:[[1,2],[3,6]],rejected:changed.length,
      source:platform==='ios'?'Metal RGBA x6':'PixelCopy PNG',sha256:hash}));
  }
}
