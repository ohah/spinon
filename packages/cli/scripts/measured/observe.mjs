import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeList({web,host,agent,events,observe,inspect,save,capture,until}) {
  const step=!web&&!host.device&&process.env.SPINON_LIST_STEP==='1';
  let target;
  for(let stage=0;stage<7;stage++){
    if(stage===3||stage===6){
      if(web)agent('eval',stage===3?'window.scrollTo(0,438)':'window.scrollTo(0,0)');
      else if(step){
        const [from,to]=stage===3?['1700','850']:['620','1990'];
        for(const [kind,y] of [['DOWN',from],['MOVE',to],['UP',to]]){
          host.android('input','motionevent',kind,'800',y);
          await sleep(220);
        }
      }else host.swipe(stage===3);
      await sleep(1400);
    }else if(stage){
      const {x,y,width,height}=target.frame;
      const point=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
      if(web){
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      }else host.tap(...point);
    }
    const name='stage-'+stage;
    const expanded=[1,4].includes(stage);
    let rows,scene;
    try {
      await sleep(640);
      await until(name,()=>{
        const errors=events.filter(e=>e.type.endsWith('-error'));
        if(errors.length){
          save(name+'-error',errors.map(({type,code,revision})=>({type,code,revision})));
          assert.fail(errors.at(-1).type);
        }
        rows=observe();
        scene=inspect();
        return scene&&rows.some(r=>/^곡 \d+$/.test(r.label))&&
          rows.some(r=>r.label==='선택 '+target?.label.slice(2))===expanded;
      },12000);
    }finally{
      const submitted=step?events.filter(e=>e.type==='document-frame').map(({revision,frame,count,sceneKey})=>
        ({revision,frame,count,sceneKey})):undefined;
      save(name,{rows,submitted,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const buttons=rows.filter(r=>/^곡 \d+$/.test(r.label));
    if(stage===0||stage===3) target=web?buttons.filter(r=>r.frame.y>=0)[2]:buttons[2];
    console.log(name,scene.scroll,scene.nodes.length,buttons[0].label,buttons.at(-1).label,target?.label);
    assert.equal(scene.generation,1);
    const frame=await until('제출',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    assert.equal(scene.frame,frame.frame);
    assert.deepEqual(frame.sceneKey,scene.sceneKey);
  }
}
