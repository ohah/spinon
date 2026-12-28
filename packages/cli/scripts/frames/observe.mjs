import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeFrames({web,host,agent,events,observe,inspect,save,capture,until}) {
  const stepped=!web&&!host.device&&process.env.SPINON_FRAME_STEP==='1';
  const actions=['start','top','again','add','end','clamp','back','stop','add'];
  let previous,button,count=0;
  for(const [i,action] of actions.entries()){
    const name='stage-'+i;
    if(action==='add'){
      const {x,y,width,height}=button.frame;
      const point=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
      if(web){
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      }else host.tap(...point);
      count+=3;
    }else if(i){
      const up=action==='end'||action==='clamp';
      if(web)agent('eval','window.scrollBy(0,'+(up?1100:-1100)+')');
      else if(stepped){
        const [from,to]=up?['1700','850']:['620','1990'];
        for(const [kind,y] of [['DOWN',from],['MOVE',to],['UP',to]]){
          host.android('input','motionevent',kind,'800',y);
          await sleep(220);
        }
      }else host.swipe(up);
      await sleep(1200);
    }
    let rows,scene;
    try{
      await sleep(700);
      await until(name,()=>{
        assert.ok(!events.some(e=>e.type.endsWith('-error')));
        rows=observe();
        scene=inspect();
        if(!scene||!rows.length)return false;
        if(action==='clamp'||action==='end')return scene.scroll[1]>0&&rows.some(r=>r.label==='마지막 줄');
        button=rows.find(r=>web?r.tag==='button':r.role?.endsWith('Button'));
        return scene.scroll[1]===0&&button&&rows.some(r=>r.label==='합계 '+count);
      });
    }finally{
      save(name,{action,stepped,rows,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const frame=await until('제출',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    assert.equal(frame.frame,scene.frame);
    assert.deepEqual(frame.sceneKey,scene.sceneKey);
    console.log(name,action,count,scene.scroll,scene.frame,previous?scene.frame-previous.frame:0,scene.sceneKey?.sequence);
    previous=scene;
  }
}
