import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {collect} from '../editor-input/production.mjs';
import {sources} from '../editor-state/source.mjs';

await collect(framework=>sources(framework,import.meta.url),async ({host,web,platform,record,save,apple})=>{
  let labels;
  function tap(index){
    const {x,y,width,height}=labels[index].frame;
    host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
  }
  const phases=['ready','needed','typed','erased','locked','disabled','restored','optional','done'];
  for(const [i,step] of phases.entries()){
    if(step==='typed'){
      tap(1);
      await sleep(800);
      if(web)host.insert('7');
      else if(platform==='android')host.android('input','text','7');
      else apple('text','7');
    }else if(step==='erased'){
      if(web)host.press('Backspace');
      else if(platform==='android')host.android('input','keyevent','67');
      else apple('key','42');
    }else if(i){
      if(step==='locked'){
        tap(0);
        await sleep(600);
      }
      tap(2);
    }
    let tree;
    for(let count=0;count<12;count++){
      await sleep(count?250:640);
      tree=host.observe('Check',{focus:true});
      if(tree.some(r=>r.label?.startsWith('State '+i+' ')))break;
    }
    const image=join(record,step+'.png');
    host.capture(image);
    const matches=web?host.evaluate(`(()=>{
      const x=document.getElementById('field');
      return [x.willValidate,x.validity.valueMissing,x.validity.valid,x.matches(':valid'),x.matches(':invalid'),
        x.required,x.disabled,x.readOnly,document.activeElement===x];
    })()`):undefined;
    save(step,{tree,matches,png:digest(readFileSync(image)),snapshot:web?digest(readFileSync(image+'.txt')):undefined});
    labels=tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    console.log(step,labels.map(r=>r.label).join('|'));
    assert.equal(labels.length,6);
    assert.ok(labels[5].label.startsWith('State '+i+' '));
    assert.equal(labels[2].label,'Next');
  }
});
