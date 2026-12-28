import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {createHash} from 'node:crypto';
import {decodeRgbaPng} from '../read-png-rgba.mjs';

const root=new URL('../../../',import.meta.url);
const captured=resolve(process.argv[2]);
const read=file=>readFileSync(new URL(file,root));
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const input=read('tests/fixtures/css/references/c08-block-flow-v1.json');
assert.equal(digest(input),'caf197670dadb46d47d0e8be95ce4beba662d0d13342210bdb433a3967db0d60');
const {fixture,captureTool,observations}=JSON.parse(input);
for(const type of ['inventory','html','runtimeSource']){
  assert.equal(digest(read(fixture[type+'Path'])),fixture[type+'Sha256']);
}
for(const part of [captureTool,...captureTool.dependencies])assert.equal(digest(read(part.path)),part.sha256);

const groups=['root','group','first','second','hidden','hidden-child','last'];
const visible=['root','hero','hero-child','group','first','second','last'];
const points=[[10,5,96,165,250],[10,20,51,102,255],[10,40,225,29,72],
  [10,60,249,115,22],[150,60,16,24,39],[10,75,34,197,94]];
function samples(n){
  return points.map(([x,y,...rgb])=>({x:Math.floor((x+.5)*n),y:Math.floor((y+.5)*n),rgba:[...rgb,255]}));
}
function pixels(file,n){
  const png=decodeRgbaPng(readFileSync(file));
  assert.deepEqual([png.width,png.height],[320*n,240*n]);
  return samples(n).map(({x,y})=>({x,y,rgba:png.getPixel(x,y)}));
}
function mobile(platform,base,n){
  const lines=readFileSync(base+'.txt','utf8').trimEnd().split('\n');
  const ios=platform==='ios';
  const expected=['host',...ios?['prepare']:[],'attach',...ios?['configure']:[],'scale',
    'initial','eval','environment','pending',...ios?['request']:[],'draw','stale','result',
    'ok','detach',...ios?[]:['pixelCopy'],'done'];
  assert.deepEqual(lines.map(s=>s.split(' ')[0]),expected);
  const fields={};
  for(const line of lines){
    const [name,status]=line.split(' ');
    assert.equal(status,['ok','done'].includes(name)?undefined:name==='scale'?String(n):
      ['pending','stale'].includes(name)?'-12':'0',name);
    fields[name]=line.slice(name.length+3);
  }
  const {initial,eval:loaded,environment,draw,attach,result}=fields;
  assert.match(initial,/^environment_revision=0 layout=empty /);
  assert.match(loaded,/document_revision=36 render_tree_revision=9 document_nodes=9 /);
  assert.match(environment,/^environment_revision=1 layout=ready boxes=7 generation=1 document_revision=36 render_tree_revision=9 /);
  assert.match(draw,/^presented boxes=7 environment_revision=1 document_revision=36 render_tree_revision=9 style_revision=0 /);
  const size=320*n+'x'+240*n;
  assert.ok(draw.includes(' viewport_css_px=320x240 surface_texture='+size+' '));
  assert.ok(attach.split(' ').includes('size='+size));
  assert.match(attach,ios?/^backend=Metal .*format=Bgra8Unorm /:/^backend=(Gl|Vulkan) .*format=Rgba8Unorm /);
  const {schema,generation,document,render,style,width,height,sequence,...record}=JSON.parse(result);
  assert.deepEqual([schema,generation,document,render,style,width,height],
    ['S08_BLOCK_OBSERVATION',1,36,9,0,320,240]);
  assert.ok(Number.isSafeInteger(sequence)&&sequence>0);
  if(!ios)assert.match(fields.pixelCopy,/^sRGB /);
  const rgba=ios?JSON.parse(draw.match(/ surface_pixel_samples_json=(\[.*?\])(?: |$)/)[1]):pixels(base+'.png',n);
  return {...record,rgba};
}

function compare(record,n,web){
  const ref=observations[n-1];
  if(web){
    assert.equal(record.fixtureId,fixture.id);
    assert.deepEqual(record.viewport,ref.viewport);
    assert.deepEqual(record.environment,ref.environment);
  }else{
    assert.equal(record.environment,1);
    assert.deepEqual(record.boxes,visible);
  }
  assert.deepEqual(record.rgba,samples(n));
  assert.equal(record.nodes.length,9);
  let max=0;
  const changes=[];
  for(const [i,{id,rect,properties}] of record.nodes.entries()){
    const oracle=ref.nodes[i];
    assert.equal(id,oracle.id);
    assert.deepEqual(Object.keys(properties).sort(),Object.keys(oracle.properties).sort());
    for(const [key,want] of Object.entries(oracle.properties)){
      const value=properties[key];
      if(value!==want)changes.push([id,key,want,value]);
    }
    for(const field of ['x','y','width','height']){
      assert.ok(Number.isFinite(rect[field]));
      const delta=Math.abs(rect[field]-oracle.rect[field]);
      assert.ok(delta<=(id.startsWith('hidden')?0:.5),id+'.'+field);
      max=Math.max(delta,max);
    }
  }
  // 기존 C08에서 진단용으로 둔 기본 글꼴 차이도 SC-CSS-001 결과에 포함한다.
  const known=groups.map(id=>[id,'font-family','"Apple SD Gothic Neo"','serif']);
  if(web||changes.length===0)assert.deepEqual(changes,[]);
  else assert.deepEqual(changes,known);
  return {max,changes};
}

let failures=0;
for(const platform of ['web','android','ios']){
  const web=platform==='web';
  const dir=join(captured,platform);
  if(web)assert.match(JSON.parse(readFileSync(join(dir,'browser.json'))).captureResult.product,/^Chrome\/159\./);
  for(const n of [1,2]){
    const base=join(dir,String(n));
    const record=web?{...JSON.parse(readFileSync(base+'.json')),rgba:pixels(base+'.png',n)}:mobile(platform,base,n);
    const {max,changes}=compare(record,n,web);
    const corrupt=[
      r=>r.nodes.pop(),r=>r.nodes[1]=r.nodes[0],r=>r.nodes[6].rect.y=.01,
      r=>r.nodes[2].rect.width+=.51,r=>r.nodes[1].properties['font-family']='serif',
      r=>r.rgba[0].rgba=[255,0,0,255],r=>r.rgba[2].rgba=[0,255,0,255],
      r=>r.rgba=samples(3-n),...web?[r=>r.viewport.deviceScaleFactor=3-n]:
        [r=>r.boxes.push('hidden-child'),r=>r.environment=0]];
    for(const change of corrupt){
      const copy=structuredClone(record);
      change(copy);
      assert.throws(()=>compare(copy,n,web),{name:'AssertionError'});
    }
    console.log(JSON.stringify({platform,dpr:n,strict:changes.length?'실패':'통과',
      computed:45-changes.length,changes,max,geometry:36,pixels:6,rejected:corrupt.length}));
    if(changes.length)failures++;
  }
}
if(process.argv.includes('--strict')&&failures)process.exitCode=1;
