import assert from 'node:assert/strict';
import {face,fontId,image,imageId} from '../asset-urls/fixture.mjs';
import {checkOwners,styles} from '../style-folders/checks.mjs';
import {feature} from './fixture.mjs';
export {runtimeId} from './fixture.mjs';

export function checkBaseline(rows,updated) {
  const expected=[];
  for(const os of ['android','ios'])for(const tool of ['vite','rspack']){
    const key=os+'-'+tool;
    expected.push([key,'source','ok initial=false deferred=3'],
      [key,'feature-dynamic','graph Reference'],[key,'feature-entry','style 지연 스타일의 청크 연결 오류']);
  }
  assert.deepEqual(rows,expected);
  assert.deepEqual(updated,expected.map(([key,kind,value])=>
    [key,kind,kind==='feature-entry'?'ok initial=false deferred=3':value]));
}

export function checkChanges(rows,builds) {
  assert.deepEqual(rows,builds.filter(row=>row.platform!=='web').map(row=>{
    const {manifest,candidate}=row;
    const changed=manifest.resources.filter(r=>candidate[r.id]!==r.objectId);
    assert.equal(changed.length,1);
    const id=changed[0].id;
    assert.equal(id,row.sources[1].resourceId);
    const affectedFeatureIds=row.dependencies.filter(d=>d.resourceIds.includes(id)).map(d=>d.id);
    assert.deepEqual(affectedFeatureIds,['main',feature.id]);
    return {key:row.platform+'-'+row.bundler,newObject:candidate[id],affectedFeatureIds,
      unknownScope:'app',unknownObjects:new Set(Object.values(candidate)).size};
  }));
}

export function checkSources(old,row) {
  assert.equal(old.entries,null);
  assert.deepEqual(row.sources,old.sources);
  assert.deepEqual(row.owners,old.owners);
  checkOwners(row,'entry');
  const entryChunkId=row.owners[0].chunkId;
  assert.deepEqual(row.entries,[{...feature,entryChunkId}]);
  const main={id:'main',entryChunkId:'app.js'},panel={id:feature.id,entryChunkId};
  const web=row.platform==='web';
  const scripts=web?row.files.filter(id=>id.endsWith('.js')):row.manifest.chunks.map(c=>c.id);
  const assets=web?[image,face,...styles]:[imageId,fontId,...row.sources.map(s=>s.resourceId)];
  assert.deepEqual(row.dependencies,[
    {...main,chunkIds:scripts.slice().sort(),resourceIds:[...scripts,...assets].sort()},
    {...panel,chunkIds:[entryChunkId],resourceIds:[entryChunkId,...assets].sort()},
  ]);
  if(web){
    assert.equal(old.dependencies,null);
    return;
  }
  const {manifest:m}=old;
  assert.deepEqual(m.features,[main]);
  assert.equal(m.chunks.find(c=>c.id===entryChunkId).kind,'dynamic');
  const start=m.chunks.find(c=>c.id==='app.js');
  assert.deepEqual(start.dependencies.filter(d=>d.chunkId===entryChunkId),
    [{kind:'dynamic',specifier:'./'+entryChunkId,chunkId:entryChunkId}]);
  const chunks=m.chunks.map(c=>c.id===entryChunkId?{...c,kind:'entry'}:c);
  assert.deepEqual(row.manifest,{...m,snapshotId:row.manifest.snapshotId,features:[main,panel],chunks});
}
