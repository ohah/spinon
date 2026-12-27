import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const load = path=>JSON.parse(readFileSync(new URL(path+'.json',import.meta.url)));
for (const p of ['web','ios','android']) {
  const dev=load('dev-'+p).data;
  const reference=load('../s12-preview-2026-12-28/'+p).data;
  const observations = s=>s.events.filter(e=>e.file || e.type==='frame')
    .map(({generation,type,file,line,column,level,args,value})=>[generation,type,file,line,column,level,args,value]);
  assert.deepEqual(observations(dev),observations(reference));
  assert.equal(dev.revision,6);
  const profile=load('profile-'+p).data;
  assert.equal(profile.scope,'rspack');
  assert.equal(profile.session,dev.session);
  assert.deepEqual(profile.builds.map(b=>b.sha256),
    dev.events.filter(e=>e.bundler==='rspack').map(e=>e.sha256));
  assert.equal(profile.builds.length,5);
  for(const bundler of ['rspack','vite']) {
    const result=load(bundler+'-'+p);
    assert.equal(result.bundler,bundler);
    assert.equal(result.platform,p);
    assert.equal(result.mode,'production');
    assert.deepEqual(result.frames.map(f=>f.value),[0,1,2,3]);
    if (p==='web') assert.deepEqual(result.frames.map(f=>f.name),['0','1','2','3']);
    else {
      assert.deepEqual(result.frames.map(f=>f.frame),[1,2,3,4]);
      assert.deepEqual(result.frames.map(f=>f.document),[1,2,3,4]);
      assert.deepEqual(result.files,load(bundler+'-android').files);
    }
  }
  console.log(p,'개발 세대와 두 빌드의 입력·표시 일치');
}
