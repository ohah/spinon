import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
for (const p of ['web','android','ios']) {
  const web=p==='web';
  const load = name=>{
    const text = readFileSync(new URL(name+'.json',import.meta.url),'utf8');
    assert.doesNotMatch(text,/private-value|\/Users\/|\/private\//);
    return JSON.parse(text).data.events;
  };
  const baseline=load('before-'+p).at(-1);
  assert.equal(baseline.type, web ? 'frame' : 'runtime-error');
  assert.equal(baseline.candidates,undefined);
  const events=load(p);
  const pick=type=>events.filter(e=>e.type===type);
  const execution=web ? 'browser' : 'spinon-js-runtime';
  const builds=[...pick('built'),...pick('reloaded')];
  assert.deepEqual(builds.map(e=>e.generation),[1,2,3,4,5,6,7]);
  assert.ok(builds.every(e=>e.execution===execution));
  const location=e=>[e.generation,e.file,e.line,e.column,e.api];
  assert.deepEqual(pick('build-error').map(location),[[1,'App.jsx',1,28,'node:fs']]);
  const buffer=[2,'App.jsx',2,17,'Buffer'];
  const warnings=web ? [buffer] : [[1,'App.jsx',2,17,'window'],buffer,
    [5,'App.jsx',2,15,'canvas'],[6,'App.jsx',2,17,'navigator.serviceWorker']];
  assert.deepEqual(pick('host-warning').map(location),warnings);
  assert.deepEqual(pick('runtime-error').map(e=>[e.generation,e.execution,e.candidates]),
    warnings.map(w=>[w[0],execution,[w[4]]]));
  assert.deepEqual(pick('frame').map(e=>e.value),web ? [42,40,42,15,9,3,0,1] : [40,42,0,0,1]);
  console.log(p,'전역 경계와 저장 복구 일치');
}
