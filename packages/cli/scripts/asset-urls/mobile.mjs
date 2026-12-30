import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {buildGraph} from '../../src/graph.mjs';
import {digest} from '../../src/graph-files.mjs';
import {mobile} from '../record-host.mjs';

const [dest,platform,bundler,id,socket,scene]=process.argv.slice(2);
assert.ok(!scene || ['folders','features'].includes(scene));
const {save,runtimeId='runtime:0.1.0:chunk-styles'}=scene==='features' ? await import('../feature-entries/fixture.mjs') :
  scene ? await import('../style-folders/fixture.mjs') : await import('./fixture.mjs');
assert.ok(dest && ['vite','rspack'].includes(bundler));
assert.ok(platform==='android'?/^emulator-\d+$/.test(id):
  platform==='ios' && /^[a-f0-9-]{36}$/i.test(id) && socket && process.env.SPINON_SIM_DEVICE_SET);
const dir=resolve(dest),project=join(dir,'project'),out=join(dir,'build');
mkdirSync(dir);
save(project);
const report=await buildGraph(project,out,platform,bundler,'dev.spinon.styles',runtimeId,{});
if(scene==='features') {
  const {featureEntries,featureDependencies}=report;
  writeFileSync(join(dir,'features.json'),JSON.stringify({featureEntries,featureDependencies},null,2)+'\n');
}
const host=mobile(platform,out,JSON.parse(readFileSync(join(out,'preview.json'))),id,socket);
try {
  const device=await host.start();
  const frames=[];
  for(const label of ['Open','Ready']){
    let rows,button;
    for(let i=0;i<20;i++){
      await delay(250);
      rows=host.observe('XXXX');
      button=rows.find(r=>r.label===label && r.role.endsWith('Button'));
      if(button?.enabled && rows.some(r=>r.label==='XXXX'))break;
    }
    const file=join(dir,label+'.png');
    host.capture(file);
    frames.push({label,rows,sha256:digest(readFileSync(file))});
    writeFileSync(join(dir,'observed.json'),JSON.stringify({platform,bundler,device,frames},null,2)+'\n');
    console.log(label,JSON.stringify(rows.map(r=>[r.label,r.frame])));
    assert.ok(button?.enabled && rows.some(r=>r.label==='XXXX'));
    const {x,y,width,height}=button.frame;
    if(label==='Open')host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
}finally{
  host.close();
}
