import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {collect} from '../editor-input/production.mjs';
import {sources} from './source.mjs';

await collect(sources,async ({host,web,platform,record,save,apple})=>{
  async function capture(step) {
    let tree;
    for(let i=0;i<12;i++){
      await sleep(i?250:700);
      tree=host.observe('Focus',{focus:true});
      if(tree.some(r=>r.label?.startsWith('State')&&(step!=='leave'||r.label.length>8)))break;
    }
    const png=join(record,step+'.png');
    host.capture(png);
    const active=web?host.evaluate('document.activeElement.id || document.activeElement.localName'):undefined;
    save(step,{tree,active,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    const controls=tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    console.log(step,controls.map(r=>r.label).join('|'));
    // iOS에서 같은 커서를 다시 누르면 시스템 편집 메뉴가 입력란 뒤에 붙을 수 있다.
    if(platform==='ios'&&step==='same'&&controls.length>7){
      assert.deepEqual(controls.slice(7).map(r=>[r.role,r.label]),
        ['Select','Select All','AutoFill'].map(label=>['AXStaticText',label]));
    }else assert.equal(controls.length,7);
    return controls;
  }
  let controls=await capture('ready');
  for(const [step,index] of [['first',1],['same',1],['edit',-1],['second',2],['back',1],['leave',0]]){
    if(index===-1){
      if(web)host.insert('7');
      else if(platform==='android')host.android('input','text','7');
      else apple('text','7');
    }else{
      const {x,y,width,height}=controls[index].frame;
      host.tap(...[x+width*.86,y+height/2].map(n=>String(Math.round(n))));
    }
    controls=await capture(step);
  }
});
