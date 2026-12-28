import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {setTimeout as sleep} from 'node:timers/promises';

export async function observeNested({web,host,agent,events,observe,inspect,save,capture,until,socket}){
  const ios=!!host?.device;
  const clean=s=>({...s,id:undefined,session:undefined});
  const apple=async (duration,end='148',delta='8')=>{
    const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
    try{
      await promisify(execFile)(IDB||'idb',['--companion',socket,'ui','swipe',
        '185','464','185',end,'--duration',duration,'--delta',delta],
        {env:{PATH,USER,HOME,TMPDIR},timeout:20000});
    }catch{throw new Error('iOS 이동 실패');}
  };
  const motion=(kind,y)=>host.android('input','motionevent',kind,'500',String(y));
  const tap=y=>{
    if(web){
      agent('mouse','move','40',String(y));
      agent('mouse','down','left');
      agent('mouse','up','left');
    }else host.tap('80',String(Math.round(ios?62+y:128+2.625*y)));
  };
  const moveInner=()=>agent('eval','document.querySelector(".list").scrollTo(0,500)');
  const summary=({nodes,scale=1,scroll,frame})=>[
    frame,scroll[1],nodes.filter(n=>n.tag==='div').map(n=>n.bounds?.[2]/scale),
    nodes.filter(n=>n.tag==='button').map(n=>n.bounds?.[1]/scale)];
  async function record(name){
    await sleep(900);
    let scene,rows;
    try{
      await until(name,()=>{
        const errors=events.filter(e=>e.type.endsWith('-error'));
        if(errors.length)assert.fail(errors.at(-1).type);
        rows=observe();
        scene=inspect();
        return rows.length&&scene.nodes.some(n=>n.tag==='button');
      });
    }finally{
      save(name,{rows,scene:scene&&clean(scene)});
      capture(name);
    }
    console.log(name,...summary(scene),rows.map(r=>r.label).filter(Boolean).join('|'));
    return scene;
  }
  await record('start');
  tap(32);
  const samples=[];
  function sample(){
    const scene=inspect();
    if(scene&&samples.at(-1)?.frame!==scene.frame){
      samples.push(clean(scene));
      console.log('sample',...summary(scene));
    }
  }
  await sleep(220);
  sample();
  if(web)moveInner();
  else if(!ios){
    motion('DOWN',1160);
    await sleep(90);
    motion('MOVE',870);
  }
  const swipe=ios?apple('3.4'):null;
  const untilTime=Date.now()+2200;
  while(Date.now()<untilTime){
    await sleep(120);
    sample();
  }
  if(!web&&!ios){
    for(const y of [760,660,560]){
      motion('MOVE',y);
      await sleep(150);
      sample();
    }
    motion('UP',560);
  }
  if(swipe)await swipe;
  save('motion',samples);
  if((await record('changed')).scroll[1]!==0)assert.fail('교체 후 문서 이동');
  tap(148);
  await record('first');
  async function drag(outer){
    if(web){
      if(outer)agent('eval','window.scrollTo(0,1200)');
      else moveInner();
    }else if(ios)await apple('0.7');
    else {
      motion('DOWN',1160);
      await sleep(180);
      motion('MOVE',140);
      await sleep(230);
      motion('UP',140);
    }
    await sleep(1000);
  }
  if(web)agent('eval','document.querySelector(".list").scrollTo(0,48)');
  else if(ios)await apple('1.6','416','3');
  else {
    motion('DOWN',1160);
    await sleep(150);
    motion('MOVE',1034);
    await sleep(150);
    motion('CANCEL',1034);
  }
  const partial=await record('partial');
  const first=partial.nodes.filter(n=>n.tag==='button')[1];
  const y=first.bounds[1]/(partial.scale||1);
  assert.ok(y>52&&y<84,'두 버튼의 일부가 보여야 합니다');
  await sleep(320);
  tap((116+y+64)/2);
  await record('partial-first');
  tap((436+y+352)/2);
  await record('partial-last');
  await drag(false);
  await record('inner');
  tap(404);
  await record('last');
  await drag(true);
  await record('outer');
}
