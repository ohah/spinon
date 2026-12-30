import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';
import {changed,face,font,fontId,image,imageId,tile} from './fixture.mjs';

const load=(key,file)=>readFileSync(join(process.argv[2],key,file));
const read=(key,file)=>JSON.parse(load(key,file+'.json'));
const before=read('before','result'),after=read('after','result');
const scene=process.argv[3];
assert.ok(!scene || ['folders','features'].includes(scene));
const features=scene==='features' && await import('../feature-entries/checks.mjs');
const folders=scene && await import('../style-folders/checks.mjs');
const styles=folders?folders.styles:['theme.css','type.css'];
const assets=[...styles,image,face];
const sha=bytes=>'sha256:'+digest(bytes);

function checkBrowser(key,rows) {
  assert.deepEqual(rows.map(r=>r.key),key==='before'?['reference']:['reference','vite','rspack']);
  for(const row of rows) {
    assert.ok(row.initial.includes('index.html'));
    assert.deepEqual(row.initial,row.requests.slice(0,row.initial.length));
    for(const file of assets) {
      if(row.key==='reference' && styles.slice(2).includes(file)) continue;
      assert.ok(!row.initial.includes(file));
      assert.equal(row.requests.filter(x=>x===file).length,1);
    }
    if(features && row.key!=='reference'){
      const build=after.builds.find(b=>b.bundler===row.key && b.platform==='web');
      const [{entryChunkId}]=build.entries;
      assert.ok(!row.initial.includes(entryChunkId));
      assert.equal(row.requests.filter(x=>x===entryChunkId).length,1);
    }
    assert.ok(row.requests.indexOf(styles[0])<row.requests.indexOf(styles[1]));
    assert.deepEqual(row.measure,{title:'Ready',width:80,path:image});
    assert.equal(row.sha256,digest(load(key,row.key+'.png')));
    assert.equal(row.sha256,before.rows[0].sha256);
  }
}

function checkGraph({manifest:m,packet,candidate,platform},app) {
  assert.equal(m.graphSchemaVersion,1);
  assert.equal(m.target.platform,platform);
  assert.equal(m.runtimeId,features?features.runtimeId:'runtime:0.1.0:chunk-styles');
  assert.deepEqual({...app,snapshotId:m.snapshotId},m);
  const entry=m.chunks.find(c=>c.id==='app.js');
  assert.equal(entry.kind,'entry');
  const lazy=m.chunks.filter(c=>c!==entry && c.kind===(features?'entry':'dynamic'));
  assert.deepEqual(entry.resourceIds,[]);
  assert.equal(lazy.length,1);
  const resource=id=>m.resources.find(r=>r.id===id);
  assert.equal(resource('app.css'),undefined);
  if(!folders) {
    assert.deepEqual(lazy[0].resourceIds,['theme.css']);
    assert.deepEqual(resource('theme.css').references,[
      {kind:'stylesheet-import',resourceId:'type.css'},{kind:'asset-url',resourceId:imageId},
    ]);
    assert.deepEqual(resource('type.css').references,[{kind:'asset-url',resourceId:fontId}]);
  }
  assert.equal(resource(imageId).objectId,sha(tile));
  assert.equal(resource(fontId).objectId,sha(font));
  const prior=Object.fromEntries(m.resources.map(r=>[r.id,r.objectId]));
  const edit=folders?folders.checkStyles(m,lazy[0],resource):{id:imageId,before:tile,after:changed};
  assert.notEqual(sha(edit.before),sha(edit.after));
  assert.deepEqual(candidate,{...prior,[edit.id]:sha(edit.after)});
  assert.equal(packet.payloadBytes,edit.after.length);
  assert.equal(packet.targetBytes,m.objects.reduce((sum,o)=>sum+o.sizeBytes,0)-edit.before.length+edit.after.length);
  assert.equal(packet.reusedBytes+edit.after.length,packet.targetBytes);
  assert.ok(packet.metadataBytes>0);
  assert.equal(packet.wireBytes,packet.payloadBytes+packet.metadataBytes);
  assert.equal(packet.oneByteBelow,'Size');
}

// 접근성 좌표를 스크린샷의 실제 픽셀로 환산한다. 단순한 폰트명 일치로 통과시키지 않는다.
function pixels(bytes,ready,s,units,button,text) {
  const {width,height,rgba,getPixel}=decodeRgbaPng(bytes);
  let ink=0,x0=width,y0=height,x1=-1,y1=-1;
  for(let i=0;i<rgba.length;i+=4) {
    if(Math.abs(rgba[i]-218)>=8 || Math.abs(rgba[i+1]-16)>=8 || Math.abs(rgba[i+2]-102)>=8 || rgba[i+3]<=240)continue;
    const x=i/4%width,y=Math.floor(i/4/width);
    ink++;
    x0=Math.min(x0,x);
    y0=Math.min(y0,y);
    x1=Math.max(x1,x);
    y1=Math.max(y1,y);
  }
  if(!ready) {
    assert.equal(ink,0);
    assert.ok(button.width*units/s<100);
    return;
  }
  const near=(value,target)=>assert.ok(Math.abs(value-target)<=1,[value,target].join(' / '));
  near(button.width*units/s,120);
  near(button.height*units/s,44);
  near((text.y-button.y-button.height)*units/s,48);
  near(text.height*units/s,40);
  near((x1-x0+1)/s,80);
  near((y1-y0+1)/s,20);
  near((x0-text.x*units)/s,0);
  near((y0-text.y*units)/s,10);
  assert.ok(ink>=0.97*(x1-x0+1)*(y1-y0+1));
  for(const [x,y,color] of [[7,7,[255,0,0]],[41,7,[0,255,0]],[7,41,[0,0,255]],[41,41,[255,255,127]]]){
    const sample=getPixel(Math.round(text.x*units+x*s),Math.round(text.y*units+(y-48)*s));
    assert.deepEqual([...sample],[...color,255]);
  }
}

function checkMobile(row) {
  const {platform,bundler}=row,key=platform+'-'+bundler;
  checkGraph(row,read(key,'manifest'));
  if(features) assert.deepEqual(read(key,'features'),{featureEntries:row.entries,featureDependencies:row.dependencies});
  const o=read(key,'observed'),android=platform==='android',s=android?2.625:3;
  assert.equal(o.platform,platform);
  assert.equal(o.bundler,bundler);
  assert.equal(o.device.scale,s);
  assert.equal(o.device.version,android?'17':'iOS 26.2');
  assert.deepEqual(o.frames.map(f=>f.label),['Open','Ready']);
  for(const f of o.frames){
    const bytes=load(key,f.label+'.png');
    assert.equal(digest(bytes),f.sha256);
    const button=f.rows.find(r=>r.label===f.label && r.role.endsWith('Button') && r.enabled);
    const text=f.rows.find(r=>r.label==='XXXX');
    assert.ok(button && text);
    pixels(bytes,f.label==='Ready',s,android?1:s,button.frame,text.frame);
  }
}

assert.equal(before.product,after.product);
assert.equal(before.sha256,after.sha256);
if(features) {
  features.checkBaseline(read('','baseline'),read('','host'));
  features.checkChanges(read('','changes'),after.builds);
}
checkBrowser('before',before.rows);
checkBrowser('after',after.rows);
for(const group of [before,after])assert.equal(group.builds.length,6);
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const find=group=>group.builds.find(b=>b.platform===platform && b.bundler===bundler);
  const old=find(before),row=find(after);
  if(features) features.checkSources(old,row);
  else if(folders) folders.checkSources(old,row);
  else {
    for(const id of ['both','image','font']) {
      assert.equal(old[id].code,'BUILD');
      assert.equal(old[id].details.file,id==='image'?'theme.css':'type.css');
    }
    if(platform==='web') assert.equal(old.lazyRoot,'ok');
    else assert.equal(old.lazyRoot.code,'BUILD');
  }
  if(platform==='web') {
    assert.ok(!row.files.includes('app.css'));
    for(const name of assets)assert.ok(row.files.includes(name));
  } else checkMobile(row);
}
console.log('C02 하위 폴더의 PNG·TTF, 웹 요청과 화면, 모바일 네 묶음의 참조·변경량·표시 확인');
