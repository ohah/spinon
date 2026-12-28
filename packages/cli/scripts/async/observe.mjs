import assert from 'node:assert/strict';
import {query} from '../../src/session.mjs';
import {setTimeout as sleep} from 'node:timers/promises';

export function stale(session,revision){
  assert.throws(()=>query('inspect',{session,revision}),{code:'STALE'});
  return 'STALE';
}

export async function observeOrder({session,events,web,host,agent,observe,inspect,until,save,capture,changeStyle}){
  let previous,button;
  for(let n=0;n<=4;n++){
    const style=n===3;
    if(style){
      changeStyle();
      await until('스타일 교체',()=>events.some(e=>e.type===(web?'style-available':'style-update')&&e.generation===2));
      await until('교체 후 제출',()=>events.some(e=>e.type==='document-frame'&&e.generation===2));
    }else if(button){
      const {x,y,width,height}=button.frame;
      const point=[x+width/2,y+height/2].map(x=>String(Math.round(x)));
      if(web){
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      }else host.tap(...point);
    }
    const expected=n===0?'결과 0 대기':'결과 '+Math.min(n,2)+' SRXEMF';
    const name='stage-'+n;
    let rows,scene;
    await sleep(500);
    try{
      await until(name,()=>{
        rows=observe();
        scene=inspect();
        return rows.some(r=>r.label===expected||r.label==='번호 오류'||r.label==='취소 실패')&&
          scene?.nodes.some(r=>r.tag==='button')&&(!previous||scene.revision>previous.revision);
      },45000);
    }finally{
      save(name,{rows,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    const labels=rows.map(r=>r.label);
    console.log(name,labels.filter(s=>s?.startsWith('결과 ')||s?.startsWith('번호 ')),scene?.sceneKey);
    assert.ok(labels.includes(expected)&&labels.includes('취소 유지'));
    button=rows.find(r=>web?r.tag==='button':r.role?.endsWith('Button'));
    assert.equal(button?.label,'실행');
    if(n>=3){
      const pos=tree=>tree.nodes.find(r=>r.tag==='button').bounds[style?0:1]/(tree.scale||1);
      assert.ok(Math.abs(pos(scene)-pos(previous)-(style?20:16))<=0.5);
      assert.equal(scene.generation,2);
      if(!web){
        assert.equal(scene.pid,previous.pid);
        assert.equal(scene.sceneKey.generation,previous.sceneKey.generation);
        assert.equal(scene.sceneKey.environment,previous.sceneKey.environment);
        assert.ok(scene.sceneKey.document>previous.sceneKey.document);
        assert.ok(scene.sceneKey.render>previous.sceneKey.render);
        assert.equal(scene.sceneKey.style,previous.sceneKey.style+Number(!style));
      }
    }
    const event=await until('제출 결과',()=>events.find(e=>e.type==='document-frame'&&e.revision===scene.revision));
    const {revision,generation,source,frame,submitUs,count,sceneKey}=event;
    const report={revision,generation,source,frame,submitUs,count,sceneKey};
    assert.equal(frame,scene.frame);
    assert.equal(count,scene.nodes.length);
    assert.deepEqual(sceneKey,scene.sceneKey);
    assert.equal(Boolean(sceneKey),!web);
    if(previous)report.prior=stale(session,previous.revision);
    save('report-'+n,report);
    previous=scene;
  }
  await sleep(500);
  const labels=observe().map(x=>x.label);
  assert.ok(labels.includes('취소 유지')&&labels.includes('결과 2 SRXEMF'));
  save('final',labels.filter(x=>x==='취소 유지'||x==='결과 2 SRXEMF'));
}
