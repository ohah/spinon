import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';

export async function measure({data,host,ios,record,confirmProcess,ensureIdle,inspectIOS,inspectAndroid}){
  for(let i=1;i<=15;i++){
    const last=data.steps.at(-1);
    const [hit,...others]=last.nodes.filter(n=>n.label==='Next'&&n.enabled&&
      n.role===(ios?'AXButton':'android.widget.Button'));
    assert.ok(hit&&!others.length);
    const {x,y,width,height}=hit.frame;
    const tap=[Math.round(x+width/2),Math.round(y+height/2)];
    confirmProcess();
    if(!ios)ensureIdle();
    const before=performance.now();
    host.tap(...tap.map(String));
    const sentMs=performance.now()-before;
    const observations=[];
    let screen;
    do{
      if(observations.length)await sleep(100);
      screen=ios?inspectIOS():inspectAndroid(false);
      const elapsedMs=performance.now()-before;
      const title=screen.nodes[0]?.label??null;
      observations.push({title,elapsedMs});
      if(title&&title!==last.nodes[0].label)break;
    }while(performance.now()-before<10000);
    await record({name:'Next',tap,sentMs,observations},screen);
    assert.ok(screen.nodes.length&&screen.nodes[0].label!==last.nodes[0].label);
  }
}
