import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeClip({web,host,agent,events,observe,inspect,save,capture,until,socket}){
  let button;
  for(let i=0;i<=11;i++){
    const name='stage-'+i;
    if(i===10){
      if(web){
        agent('eval','document.querySelector(".inner").scrollTo(0,42)');
        await sleep(450);
        agent('eval','document.querySelector(".inner").scrollTo(0,250)');
      }
      else if(host.device){
        const {PATH,USER,HOME,TMPDIR}=process.env;
        execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','swipe',
          '108','267','108','142','--duration','0.8','--delta','7'],
          {env:{PATH,USER,HOME,TMPDIR},timeout:15000,stdio:'pipe'});
      }else {
        for(const [kind,y] of [['DOWN','666'],['MOVE','390'],['UP','390']]){
          host.android('input','motionevent',kind,'284',y);
          await sleep(210);
        }
      }
      await sleep(900);
    }else if(i){
      const {x,y,width,height}=button.frame;
      const point=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
      if(web){
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      }else host.tap(...point);
    }
    let scene,rows;
    try{
      await sleep(650);
      await until(name,()=>{
        assert.ok(!events.some(e=>e.type.endsWith('-error')));
        rows=observe();
        scene=inspect();
        return rows.some(r=>r.label==='단계 '+Math.min(i,9)+' 크기 1');
      },6800);
    }finally{
      save(name,{rows,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(name);
    }
    console.log(name,rows.map(r=>r.label).filter(Boolean).join('|'));
    button=rows.find(r=>r.label==='영역 검사');
    assert.ok(button);
  }
}
