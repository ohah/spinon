import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../src/graph-files.mjs';

const root=process.argv[2];
const bytes=(...parts)=>readFileSync(join(root,...parts));
const read=(...parts)=>JSON.parse(bytes(...parts));
const features=process.argv[3]==='features';
assert.ok(features || !process.argv[3]);
const runtime=features?'runtime:0.1.0:feature-styles':'runtime:0.1.0:chunk-styles';

function graph(m,platform,owner,roots,parent,child) {
  assert.equal(m.graphSchemaVersion,1);
  assert.equal(m.target.platform,platform);
  assert.equal(m.runtimeId,runtime);
  const entry=m.chunks.find(c=>c.id==='app.js');
  assert.equal(entry.kind,'entry');
  if(features){
    assert.deepEqual(m.features,[{id:'main',entryChunkId:entry.id},{id:'record',entryChunkId:owner}]);
    assert.equal(m.chunks.find(c=>c.id===owner).kind,'entry');
  }
  assert.deepEqual(entry.resourceIds,['app.css']);
  assert.ok(entry.dependencies.some(d=>d.kind==='dynamic' && d.chunkId===owner));
  assert.ok(!m.chunks.some(c=>c.dependencies.some(d=>d.kind==='static' && d.chunkId===owner)));
  assert.deepEqual(m.chunks.find(c=>c.id===owner).resourceIds,roots);
  assert.ok(m.chunks.every(c=>[owner,entry.id].includes(c.id) || !c.resourceIds.length));
  const refs=id=>m.resources.find(r=>r.id===id).references??[];
  assert.deepEqual(refs(parent),[{kind:'stylesheet-import',resourceId:child}]);
  assert.deepEqual(refs('app.css'),parent==='panel.css'?[{kind:'stylesheet-import',resourceId:'base.css'}]:[]);
  assert.ok(m.resources.every(r=>m.objects.some(o=>o.id===r.objectId && o.sizeBytes>0)));
}

function button(rows,text) {
  const matches=rows.filter(r=>r.label===text && r.role.endsWith('Button'));
  assert.equal(matches.length,1);
  assert.ok(matches[0].enabled);
  return matches[0].frame;
}

function checkScreen(platform,bundler,failed=false) {
  const dir=failed?'before':platform+'-'+bundler;
  const result=read(dir,'observed.json');
  const {device,chunkId,imports,frames}=result;
  assert.deepEqual([result.platform,result.bundler,result.runtimeId],[platform,bundler,runtime]);
  const ids=['first.css','panel.css'];
  assert.deepEqual(imports.map(s=>s.resourceId),ids);
  graph(read(dir,'manifest.json'),platform,chunkId,ids,'panel.css','child.css');
  const scale=platform==='ios'?1:device.scale;
  const labels=['Start','Ready rgb(0, 128, 0) 1','Ready rgb(0, 128, 0) 1 again'];
  assert.deepEqual(frames.map(f=>f.stage),['initial','tap','repeat'].slice(0,failed?2:3));
  for (const [i,{stage,rows,sha256}] of frames.entries()) {
    assert.equal(digest(bytes(dir,stage+'.png')),sha256);
    if (failed && i) assert.ok(rows.some(r=>r.label.startsWith('Failed InvalidStateError')));
    else assert.ok(rows.some(r=>r.label===labels[i]));
    const box=button(rows,'Open');
    assert.ok(Math.abs(box.width/scale-(i?84:116))<=1 && Math.abs(box.height/scale-(i?48:40))<=1);
  }
}

function checkRecovery(platform) {
  const dir=join('ota',platform);
  const result=read(dir,'result.json');
  assert.equal(result.platform,platform);
  assert.equal(result.bundler,'vite');
  const {device,graphs,observations}=result;
  const scale=platform==='ios'?1:device.scale;
  const {B,F}=graphs;
  for (const key of 'ABCDEF') {
    const record=graphs[key];
    const raw=bytes(dir,key+'-manifest.json');
    assert.equal(digest(raw),record.manifest);
    const m=JSON.parse(raw);
    graph(m,platform,record.owner,['theme.css'],'theme.css','spacing.css');
    if(features){
      const previous=new URL('../../../spec/internal/evidence/c02-mobile-lazy-css-2026-12-30/',import.meta.url);
      const old=JSON.parse(readFileSync(new URL('ota/'+platform+'/'+key+'-manifest.json',previous)));
      const owner=old.chunks.find(c=>c.id===record.owner);
      assert.equal(owner.kind,'dynamic');
      owner.kind='entry';
      old.features.push({id:'record',entryChunkId:owner.id});
      assert.deepEqual(m,{...old,runtimeId:runtime,snapshotId:record.snapshotId});
    }
    assert.equal(m.snapshotId,record.snapshotId);
    assert.deepEqual(record.objects,Object.fromEntries(m.resources.map(r=>[r.id,r.objectId])));
    if (key==='F') {
      const css=Buffer.from('.page { padding: 36px; }');
      assert.equal(F.objects['spacing.css'],'sha256:'+digest(css));
      assert.equal(m.objects.find(o=>o.id===F.objects['spacing.css']).sizeBytes,css.length);
    }
  }
  assert.deepEqual(Object.keys(F.objects),Object.keys(B.objects));
  assert.deepEqual(Object.keys(F.objects).filter(id=>F.objects[id]!==B.objects[id]),['spacing.css']);
  assert.deepEqual(F.transfer,{changed:['spacing.css'],reused:4,fetched:1});
  assert.ok(Number.isSafeInteger(F.wireBytes) && F.wireBytes>24 && F.wireBytes<B.wireBytes);
  let index=0;
  for (const [stage,key,water,count] of [
    ['builtin','A',0,0],['signed','B',1,0],['restart','B',1,0],['forged','B',1,0],
    ['replay','B',1,0],['throw','B',4,1],['timeout','B',6,2],['pending','E',7,2],
    ['recover','B',8,3],['next','F',9,3],['corrupt','A',0,0],
  ]) {
    for (const tap of stage==='pending'?[false]:[false,true]) {
      const {name,rows,state,png,expected}=observations[index++];
      assert.equal(name,stage+(tap?'-tap':''));
      assert.equal(digest(bytes(dir,name+'.png')),png);
      assert.equal(expected,(key==='F'?'B':key)+(tap?'+':''));
      assert.ok(rows.some(r=>r.label===expected));
      const padding=tap?({A:28,B:44,F:36})[key]:16;
      assert.ok(Math.abs(button(rows,'열기').x/scale-padding)<=1);
      if (stage==='corrupt') {
        assert.equal(state,null);
        continue;
      }
      assert.equal(state.highWater,water);
      assert.equal(state.trial,!tap && ['signed','pending','next'].includes(stage));
      assert.equal(state.starting,!tap && key!=='A');
      assert.deepEqual(state.reports.map(r=>[r.snapshotId,r.reason,r.fallback,r.highWater]),
        ['javascript','timeout','interrupted'].slice(0,count).map((reason,i)=>
          [graphs['CDE'[i]].snapshotId,reason,B.snapshotId,4+2*i]));
      assert.ok(state.reports.every((r,i)=>r.attempt<state.attempt && (!i || state.reports[i-1].attempt<r.attempt)));
    }
  }
  assert.equal(index,21);
  assert.equal(observations.length,index);
  console.log(platform,'서명 앱',index,'개 화면, 변경 CSS 24바이트, 전송',F.wireBytes,'바이트');
}

if(!features) checkScreen('android','vite',true);
for (const platform of ['android','ios']) {
  if(features){
    checkRecovery(platform);
    continue;
  }
  const {before,after}=read('comparison.json');
  for (const bundler of ['vite','rspack']) {
    const row=data=>data.builds.find(b=>b.platform===platform && b.bundler===bundler);
    assert.equal(row(before).code,'BUILD');
    assert.deepEqual(row(before).details,{file:'panel.js',line:1,column:8,specifier:'./panel.css'});
    const built=row(after);
    assert.ok(built.files.includes(built.deferred[0].chunkId));
    assert.deepEqual(built.deferred[0].imports.map(s=>s.resourceId),['panel.css']);
    checkScreen(platform,bundler);
  }
  checkRecovery(platform);
}
