import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

for (const bundler of ['vite','rspack']) {
  const load=path=>readFileSync(new URL(bundler+'/'+path,import.meta.url),'utf8').trim();
  const rows=name=>load(name+'.jsonl').split('\n').map(s=>JSON.parse(s));
  const browser=rows('browser'), direct=rows('direct');
  const list='/feed?q=1&q=2#list', detail='/feed/42?tab=comments', next='/feed/43?tab=next';
  assert.deepEqual(browser.map(r=>r.path),[list,detail,next,list,detail,next,list,next,list,list]);
  assert.deepEqual(browser.map(r=>r.visit.depth),[0,1,1,0,1,1,0,1,0,0]);
  assert.deepEqual(browser.map(r=>Number(r.button)),[10,42,43,11,42,43,11,43,11,10]);
  assert.equal(new Set(browser.map(r=>r.visit.owner)).size,1);
  assert.equal(new Set(browser.map(r=>r.visit.key)).size,5);
  for (const r of browser) {
    assert.equal(r.path,r.visit.href);
    if(r.path===list) assert.equal(r.visit.key,browser[0].visit.key);
  }
  assert.equal(browser[5].visit.key,browser[7].visit.key);
  assert.equal(direct.length,2);
  assert.equal(direct[0].path,detail);
  assert.equal(direct[0].button,'42');
  assert.deepEqual(direct[0],direct[1]);
  for (const platform of ['web','android','ios']) {
    const {data}=JSON.parse(load(platform+'.json'));
    assert.equal(data.platform,platform);
    assert.equal(data.events[0].bundler,bundler);
    assert.equal(data.generation,1);
    assert.ok(!data.events.some(e=>e.type.includes('error') || e.type==='host-warning'));
    const frames=data.events.filter(e=>e.type==='frame');
    assert.deepEqual(frames.map(f=>f.value),[10,42,43,11,42,43,11]);
    if (platform!=='web') {
      assert.ok(frames.every(f=>f.source==='os-capture' && f.pid===frames[0].pid));
      assert.deepEqual(frames.map(f=>f.document),[1,2,3,4,5,6,7]);
    }
  }
  console.log(bundler,'위치와 화면 순서, 교체와 복귀, 방문 키, 상세 URL 새로고침 일치');
}
