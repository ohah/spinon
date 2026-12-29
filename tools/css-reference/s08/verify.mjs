import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {pixels,samples,mobile,compare} from './comparison.mjs';

const captured=resolve(process.argv[2]);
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
