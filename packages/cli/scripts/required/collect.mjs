import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {collect} from '../editor-input/production.mjs';
import {sources} from '../editor-state/source.mjs';

await collect(framework=>sources(framework,import.meta.url),async ({host,web,record,save})=>{
  let button;
  for(const [i,step] of ['ready','needed','locked','disabled','restored','done'].entries()){
    if(button){
      const {x,y,width,height}=button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    let tree;
    for(let count=0;count<12;count++){
      await sleep(count?250:630);
      tree=host.observe('Check',{focus:true});
      if(tree.some(r=>r.label?.startsWith('State '+i+' ')))break;
    }
    const image=join(record,step+'.png');
    host.capture(image);
    const matches=web?host.evaluate(`(()=>{
      const x=document.getElementById('field');
      return [x.required,x.matches(':required'),x.matches(':optional'),x.hasAttribute('required')];
    })()`):undefined;
    save(step,{tree,matches,png:digest(readFileSync(image)),snapshot:web?digest(readFileSync(image+'.txt')):undefined});
    const labels=tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    console.log(step,labels.map(r=>r.label).join('|'));
    assert.equal(labels.length,6);
    assert.ok(labels[5].label.startsWith('State '+i+' '));
    button=labels[2];
    assert.equal(button.label,'Next');
  }
});
