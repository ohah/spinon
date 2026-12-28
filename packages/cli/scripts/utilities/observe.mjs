import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeUtilities({web,host,agent,observe,inspect,until,save,capture}) {
  let button,previous;
  for(const stage of ['active','plain','restored',...(web?['wide','hover']:[])]) {
    if(stage==='wide') agent('set','viewport','720','640');
    else if(stage==='hover') agent('mouse','move','160','144');
    else if(button) {
      const {x,y,width,height}=button.frame;
      const pos=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
      if(web) {
        agent('mouse','move',...pos);
        agent('mouse','down','left');
        agent('mouse','up','left');
      } else host.tap(...pos);
    }
    let rows,scene,style;
    try {
      await sleep(600);
      await until(stage,()=>{
        rows=observe();
        button=rows.find(n=>web?n.tag==='button':n.role?.endsWith('Button'));
        scene=inspect();
        return button?.label===(stage==='plain'?'적용':'해제')&&scene;
      });
      if(web)style=JSON.parse(agent('eval',`(()=>{
        const box=document.querySelector('.sample'),s=getComputedStyle(box);
        return {width:innerWidth,hover:box.matches(':hover'),hoverMedia:matchMedia('(hover:hover)').matches,
          axes:s.fontVariationSettings,display:s.display,gap:s.gap,align:s.alignItems,padding:s.padding,weight:s.fontWeight,radius:s.borderRadius,
          background:s.backgroundColor,color:s.color}
      })()`));
    } finally {
      save(stage,{rows,style,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(stage);
    }
    assert.equal(scene.generation,1);
    if(previous){
      assert.equal(previous.pid,scene.pid);
      assert.deepEqual(previous.nodes.map(n=>n.node),scene.nodes.map(n=>n.node));
      if(stage==='plain'||stage==='restored')assert.ok(scene.revision>previous.revision);
    }
    console.log(stage,button.label,scene.nodes.find(n=>n.tag==='p')?.bounds,style?.padding);
    previous=scene;
  }
}
