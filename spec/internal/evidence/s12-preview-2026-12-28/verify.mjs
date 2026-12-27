import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

for (const platform of ['web','android','ios']) {
  const text = readFileSync(new URL(platform+'.json',import.meta.url),'utf8');
  assert.doesNotMatch(text,/private-|secret|\/Users\/|\/private\//);
  const {data:{events,revision,generation}} = JSON.parse(text);
  assert.equal(revision,6);
  assert.equal(generation,5);
  const pick = type => events.filter(x=>x.type===type);
  const frames = pick('frame');
  assert.deepEqual(frames.map(x=>x.value),[21,8,12,8,8,12]);
  assert.deepEqual(frames.map(x=>x.generation),[1,3,3,4,5,5]);
  if (platform!=='web') assert.equal(new Set(frames.map(x=>x.pid)).size,4);
  const point = x=>[x.generation,x.file,x.line,x.column];
  assert.deepEqual(pick('console').filter(x=>x.file).map(x=>[...point(x),x.level,x.args]),[
    [1,'App.jsx',4,11,'info',2],[1,'App.jsx',6,13,'warn',1],[2,'App.jsx',1,9,'debug',1],
    [4,'dep.js',1,9,'log',1],[5,'dep.js',3,9,'log',1],
  ]);
  assert.deepEqual(pick('runtime-error').map(point),[[1,'App.jsx',7,11],[2,'App.jsx',2,7]]);
  assert.deepEqual(pick('build-error').map(point),[[3,'App.jsx',1,46]]);
  assert.equal(pick('build-error')[0].revision,3);
  const reloads = pick('reloaded');
  assert.equal(reloads.length,4);
  assert.equal(reloads[2].sha256,reloads[3].sha256);
  console.log(platform,'진단·원본 위치·화면·리로드 일치');
}
