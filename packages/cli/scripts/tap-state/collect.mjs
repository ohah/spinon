// 앱은 같은 소스로 빌드한다. 브라우저에는 마우스 대신 실제 터치 경로로 입력한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../tools/css-reference/chromium-session.mjs';
import {digest} from '../../src/graph-files.mjs';
import {collect} from '../editor-input/production.mjs';
import {sources} from '../editor-state/source.mjs';

async function exercise(record,save,read,send,screen){
  for(const [name,index] of [['ready',0],['first',1],['second',2],['off',3],['drag',1],['again',1]]){
    let point=null;
    if(index){
      const {x,y,width,height}=(await read())[index].frame;
      point=[Math.round(x+width/2),Math.round(y+height/2)];
      await send(point,name==='drag');
    }
    await sleep(960);
    const tree=await read();
    assert.equal(tree.length,6);
    const file=join(record,name+'.png');
    const events=await screen(file);
    save(name,{point,tree,events,png:digest(readFileSync(file))});
    console.log(name,tree.map(x=>x.label).join('|'));
  }
}

async function mobile({host,record,platform,save,apple}){
  const read=()=>host.observe('Tap').filter(item=>item.label&&item.role!=='AXApplication');
  for(let n=0;n<24&&!read().length;n++)await sleep(300);
  const send=([x,y],drag)=>{
    if(!drag)return host.tap(String(x),String(y));
    if(platform==='android')return host.android('input','swipe',String(x),String(y),String(x),String(y+300),'320');
    apple('swipe',String(x),String(y),String(x),String(y+120),'--duration','0.32','--delta','10');
  };
  await exercise(record,save,read,send,file=>{host.capture(file);});
}

async function web({out,build,record,save}){
  const chromiumPath=await findChromiumExecutable(),hash=await sha256File(chromiumPath);
  await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
    const evaluate=async expression=>{
      const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
      assert.equal(exceptionDetails,undefined);
      return result.value;
    };
    await page.send('Page.enable');
    await page.send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:true});
    await page.send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
    await page.send('Page.navigate',{url:pathToFileURL(join(out,'index.html')).href});
    for(let i=0;i<100&&!await evaluate('!!document.getElementById("lamp")');i++)await sleep(40);
    await evaluate(`(()=>{
      window.tapLog=[];
      for(const type of ['pointerdown','pointerup','pointercancel','click']){
        addEventListener(type,e=>tapLog.push([e.type,e.isTrusted,e.pointerType,e.target.id,
          Array.from(document.querySelectorAll('button:active'),b=>b.id).join('')]),true);
      }
      return true;
    })()`);
    save('build',{...build,device:{version:browserVersion.product,hash,scale:1,viewport:await evaluate('[innerWidth,innerHeight]')}});
    const read=()=>evaluate(`Array.from(document.querySelectorAll('.page > *'),el=>{
      const {x,y,width,height}=el.getBoundingClientRect();
      return {tag:el.localName,label:el.textContent,enabled:!el.disabled,frame:{x,y,width,height}};
    })`);
    const touch=(type,...touchPoints)=>page.send('Input.dispatchTouchEvent',{type:'touch'+type,touchPoints});
    const send=async([x,y],drag)=>{
      await touch('Start',{id:1,x,y});
      if(drag)await touch('Move',{id:1,x,y:y+120});
      await touch('End');
    };
    const screen=async file=>{
      const shot=await page.send('Page.captureScreenshot',{format:'png'});
      writeFileSync(file,Buffer.from(shot.data,'base64'),{flag:'wx'});
      return evaluate('tapLog.splice(0)');
    };
    await exercise(record,save,read,send,screen);
  }});
}

await collect(f=>sources(f,import.meta.url),mobile,web);
