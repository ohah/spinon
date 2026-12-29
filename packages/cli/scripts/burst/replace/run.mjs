// 이동과 교체를 다른 앱에서 보낸다. 순번과 대상의 검사는 보관한 원본으로도 실행한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {reasonProfiles,windowProfiles} from './inputs.mjs';
import {digest} from '../../../src/graph-files.mjs';

function inject(host,id,socket,frame,action){
  const {x,y,width,height}=frame;
  const point=[Math.round(x+width/2),Math.round(y+height/2)];
  const up=Math.round(y-height/2);
  assert([...point,up].every(n=>Number.isSafeInteger(n)&&n>0&&n<4096));
  const [a,b]=point.map(String);
  if(action==='cancel'){
    if(!socket){
      const at=a+' '+b;
      host.android('set -e; input motionevent DOWN '+at+'; input motionevent CANCEL '+at);
      return;
    }
    execFileSync(process.env.IDB||'idb',
      ['--companion',socket,'ui','tap','--duration','0.45',a,b],
      {stdio:'pipe',timeout:15000,env:(({PATH,HOME,USER,TMPDIR})=>({PATH,HOME,USER,TMPDIR}))(process.env)});
  }else if(action==='pan'){
    if(socket)execFileSync(process.env.IDB||'idb',
      ['--companion',socket,'ui','swipe','--duration','0.12','--delta','24',a,b,a,String(up)],
      {stdio:'pipe',timeout:15000,env:(({PATH,HOME,USER,TMPDIR})=>({PATH,HOME,USER,TMPDIR}))(process.env)});
    else host.android('input','swipe',a,b,a,String(up),'60');
  }else if(action==='replace'||action==='hold'){
    if(socket){
      const stream=fileURLToPath(new URL('../tap-stream.py',import.meta.url));
      const time=execFileSync(process.env.IDB_PYTHON||'python3',
        [stream,socket,id,'replace',JSON.stringify([point,point])],{encoding:'utf8',timeout:15000});
      assert.match(time.trim(),/^\d+$/);
    }else{
      const at=a+' '+b;
      host.android('set -e; input tap '+at+'; sleep 0.12; input swipe '+at+' '+at+' 180');
    }
  }else{
    assert(['first','fresh','next','removed'].includes(action));
    host.tap(a,b);
  }
}

export async function replacement({root,profile,host,id,socket,observe,until,inspect,steps,save}){
  const boundary=windowProfiles.includes(profile);
  const actions=boundary?['hold']:reasonProfiles.includes(profile)?['replace']:[profile,'first'];
  let frame;
  const follow=boundary&&profile!=='retained'?['fresh','next']:['fresh'];
  for(const action of ['start',...actions,...follow,'removed']){
    const step={action};
    steps.push(step);
    save();
    if(frame){
      const start=performance.now();
      inject(host,id,socket,frame,action);
      step.elapsedMs=Math.round(performance.now()-start);
      await sleep(1000);
    }
    const result=await until('한 버튼과 결과',()=>{
      const view=observe();
      return view.buttons.length===1&&view.labels.length===1&&view;
    });
    step.labels=result.labels;
    const button=result.buttons[0];
    step.button=button.label;
    step.frame=button.frame;
    if(!frame)frame=step.frame;
    inspect(step);
    const png=join(root,action+'.png');
    host.capture(png);
    step.png=digest(readFileSync(png));
    save();
    console.log(profile,action,step.labels,step.button,step.ui.attempts,step.scene.frame,step.frames.trace[3]);
    if(boundary){
      console.log('sceneSize',step.scene.sceneSize,'inspected',step.inspectedNodes);
      assert(step.scene.sceneSize);
    }
    if(profile==='moved'&&action==='hold')frame=step.frame;
    if(profile!=='resize')assert.deepEqual(step.frame,frame);
  }
}
