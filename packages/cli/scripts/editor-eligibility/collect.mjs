// 원본 앱과 후보 앱에 같은 입력을 보내고 단계별로 표시 결과를 보관한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {collect} from '../editor-input/production.mjs';
import {sources} from '../editor-state/source.mjs';

await collect(framework=>sources(framework,import.meta.url),async ({host,web,platform,record,save,apple})=>{
  async function capture(step){
    let tree;
    for(let i=0;i<12;i++){
      await sleep(i?250:700);
      tree=host.observe('Editor',{focus:true});
      if(tree.some(r=>r.label?.startsWith('State ')&&(step!=='done'||r.label.length>10)))break;
    }
    const png=join(record,step+'.png');
    host.capture(png);
    const matches=web?host.evaluate(`(()=>{
      const t=document.getElementById('field');
      return [':read-write',':read-only',':placeholder-shown',':enabled',':disabled'].map(q=>t.matches(q));
    })()`):undefined;
    save(step,{tree,matches,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    const controls=tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    console.log(step,controls.map(r=>r.label).join('|'),controls[1]?.value,controls[1]?.enabled);
    assert.equal(controls.length,7);
    return controls;
  }
  const tap=field=>{
    const {x,y,width,height}=field.frame;
    host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
  };
  let controls=await capture('ready');
  tap(controls[1]);
  await sleep(650);
  if(web)host.insert('7');
  else if(platform==='android')host.android('input','text','7');
  else apple('text','7');
  controls=await capture('edit');
  for(const stage of ['locked','disabled','both','absent','restored','done']){
    tap(controls[2]);
    controls=await capture(stage);
  }
});
