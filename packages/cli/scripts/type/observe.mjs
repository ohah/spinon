import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeType({web,host,agent,events,observe,inspect,save,capture,until}) {
  let button,previous;
  for(let stage=0;stage<4;stage++){
    if(stage){
      const {x,y,width,height}=button.frame;
      const point=[x+width/2,y+height/2].map(n=>String(Math.round(n)));
      if(web){
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      }else host.tap(...point);
    }
    const name='stage-'+stage;
    let rows,scene,ranges;
    try{
      await sleep(620);
      await until(name,()=>{
        const error=events.find(e=>e.type.endsWith('-error'));
        if(error){
          const {type,code,revision}=error;
          save(name+'-error',{type,code,revision});
          assert.fail(error.type);
        }
        rows=observe();
        scene=inspect();
        button=rows.find(r=>web?r.tag==='button':r.role?.endsWith('Button'));
        return scene&&button?.label===(stage%2?'줄이기':'넓히기')&&(!previous||scene.revision>previous.revision);
      },15000);
      if(web)ranges=JSON.parse(agent('eval',`Array.from(document.querySelectorAll('#app p'),p=>{
        const texts=Array.from(p.querySelectorAll('span'),span=>{
          const r=document.createRange();
          r.selectNodeContents(span);
          return r.getBoundingClientRect().toJSON();
        });
        return {texts,dir:getComputedStyle(p).direction};
      })`));
    }finally{
      save(name,{rows,ranges,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const frame=await until('제출',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    assert.equal(scene.frame,frame.frame);
    assert.deepEqual(frame.sceneKey,scene.sceneKey);
    assert.equal(scene.generation,1);
    console.log(name,scene.nodes.filter(n=>n.tag==='p').map(n=>n.bounds?.[3]).join(','),button.label);
    previous=scene;
  }
}
