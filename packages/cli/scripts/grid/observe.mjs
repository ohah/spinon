import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeLayout({events,kind,framework,web,host,agent,observe,inspect,until,save,capture,changeStyle}) {
  let button,previous;
  const labels=kind==='cascade'?['변수 설정','변수 제거']:kind==='flex'?['방향 바꾸기','원래 방향']:['두 칸으로','한 칸으로'];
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
      if(web&&kind==='grid') lines=Number(agent('eval',"(()=>{const r=document.createRange();r.selectNodeContents(document.querySelector('.label'));return new Set(Array.from(r.getClientRects(),v=>v.y)).size})()"));
    } finally {
      if(kind==='cascade'&&events.some(e=>e.type==='runtime-error'))save(name+'-failure',
        events.filter(e=>e.type==='runtime-error').map(({revision,code,type})=>({revision,code,type})));
      save(name,{rows,lines,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const nodes=scene.nodes.filter(n=>n.tag!=='#text'&&n.tag!=='main');
    console.log(name,button.label,nodes.length,nodes[4].bounds,nodes[5].bounds);
    const event=await until('제출 결과',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    assert.equal(event.frame,scene.frame);
    assert.deepEqual(event.sceneKey,scene.sceneKey);
    assert.equal(event.generation,stage<2?1:2);
    if(previous) {
      assert.equal(previous.pid,scene.pid);
      checkNodeIdentity(previous.nodes,scene.nodes,framework,stage);
    }
    previous=scene;
  }
}

// Vue의 setElementText는 문구가 바뀌면 마지막 버튼의 Text를 교체한다.
export function checkNodeIdentity(previous,current,framework,stage) {
  const replaced=framework==='vue'&&stage!==2;
  const identity=nodes=>nodes.map(n=>[n.node,n.parent,n.tag]);
  if(!replaced)return assert.deepEqual(identity(previous),identity(current));
  for(const nodes of [previous,current]){
    const button=nodes.at(-2),text=nodes.at(-1);
    assert.equal(button.tag,'button');
    assert.equal(text.tag,'#text');
    assert.equal(text.parent,button.node);
  }
  assert.deepEqual(identity(previous.slice(0,-1)),identity(current.slice(0,-1)));
  assert.ok(!previous.some(n=>n.node===current.at(-1).node));
}
