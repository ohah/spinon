import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decodeScheduler} from '../../src/inspect-scheduler.mjs';

const root=process.argv[2];
let samples=0;
for(const profile of ['strict','weighted']){
  const dir=join(root,profile);
  execFileSync(process.execPath,[fileURLToPath(new URL('./verify.mjs',import.meta.url)),dir],{stdio:'inherit'});
  const weighted=profile==='weighted';
  for(const bundler of ['vite','rspack'])for(const platform of ['android','ios']){
    let timer=0;
    for(let step=0;step<=2;step++){
      const file=join(dir,bundler,platform,step+'.json');
      const {scene}=JSON.parse(readFileSync(file,'utf8'));
      const {policy,...raw}=scene.scheduler;
      assert.equal(policy,weighted?'weighted-8-4-1-fifo':'strict-priority-fifo');
      assert.deepEqual(decodeScheduler([weighted,raw]),scene.scheduler);
      assert.deepEqual(raw.depth,[0,0,0]);
      assert.equal(raw.stopped,false);
      assert.equal(raw.peak,1);
      for(const [name,counts] of Object.entries(raw.commands)){
        const total=name==='presented'?step:name==='script'?1:0;
        assert.deepEqual(counts,{accepted:total,removed:total,failed:0,full:0});
      }
      assert.ok(raw.selected.timer>=timer);
      timer=raw.selected.timer;
      samples++;
    }
  }
}
assert.equal(samples,24);
console.log('두 정책의 장면',samples,'개');
