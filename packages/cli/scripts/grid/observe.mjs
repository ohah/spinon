import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeLayout({events,flex,web,host,agent,observe,inspect,until,save,capture,changeStyle}) {
  let button,previous;
  const labels=flex?['방향 바꾸기','원래 방향']:['두 칸으로','한 칸으로'];
  for(let stage=0;stage<5;stage++) {
    if(stage===2) {
      changeStyle();
      await until('스타일 갱신',()=>events.find(e=>e.type===(web?'style-available':'style-update')&&e.generation===2));
      await until('스타일 제출',()=>events.find(e=>e.type==='document-frame'&&e.generation===2));
    } else if(button) {
      const {x,y,width,height}=button.frame;
      const pos=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
      if(web) {
        agent('mouse','move',...pos);
        agent('mouse','down','left');
        agent('mouse','up','left');
      } else host.tap(...pos);
    }
    const name='stage-'+stage;
    const expected=labels[[0,3].includes(stage)?0:1];
    let rows,scene,lines;
    try {
      await sleep(500);
      await until(name,()=>{
        rows=observe();
        scene=inspect();
        button=rows.find(n=>web?n.tag==='button':n.role?.endsWith('Button'));
        return button?.label===expected && scene && (!previous || scene.revision>previous.revision);
      },30000);
      if(web&&!flex) lines=Number(agent('eval',"(()=>{const r=document.createRange();r.selectNodeContents(document.querySelector('.label'));return new Set(Array.from(r.getClientRects(),v=>v.y)).size})()"));
    } finally {
      save(name,{rows,lines,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const nodes=scene.nodes.filter(n=>n.tag!=='#text'&&n.tag!=='main');
    console.log(name,button.label,nodes.length,nodes[6]?.bounds,nodes[10]?.bounds);
    const event=await until('제출 결과',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    assert.equal(event.frame,scene.frame);
    assert.deepEqual(event.sceneKey,scene.sceneKey);
    assert.equal(event.generation,stage<2?1:2);
    if(previous) {
      assert.equal(previous.pid,scene.pid);
      assert.deepEqual(previous.nodes.map(n=>n.node),scene.nodes.map(n=>n.node));
    }
    previous=scene;
  }
}
