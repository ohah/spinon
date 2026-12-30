// 입력 방법별 시간 표본을 비교한 원본의 재수집 경로다. 마우스의 ms는 표본 사이의 대기 시간이다.
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../tools/css-reference/chromium-session.mjs';
import {setTimeout as sleep} from 'node:timers/promises';
import {strict as assert} from 'node:assert';
const mode=process.argv[2];
assert.ok(['time','variants','mouse'].includes(mode));
const chromiumPath=await findChromiumExecutable(),browserHash=await sha256File(chromiumPath);
const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
 const evalJS=async expression=>{
  const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
  assert.equal(exceptionDetails,undefined);return result.value;
 };
 await page.send('Page.enable');
 await page.send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:mode!=='mouse'});
 await page.send('Emulation.setTouchEmulationEnabled',mode==='mouse'?{enabled:false}:{enabled:true,maxTouchPoints:2});
 const html='<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0;height:1700px}button,span{display:block;padding:0;border:0;width:180px;height:100px}#b:active~p{background:lime}#c:active~p{background:yellow}</style><div id="box"><button id="b"><span id="child">A</span></button><button id="c" disabled>B</button><p id="signal">State</p></div>';
 await page.send('Page.navigate',{url:'data:text/html;charset=utf-8,'+encodeURIComponent(html)});
 for(let i=0;i<100&&!await evalJS('!!document.querySelector("#signal")');i++)await sleep(30);
 await evalJS(`(()=>{window.events=[];window.active=()=>Array.from(document.querySelectorAll(':active'),x=>x.id||x.localName);for(const type of ['pointerdown','pointerup','pointercancel','touchstart','touchend','touchcancel','mousedown','mouseup','click'])addEventListener(type,e=>events.push([type,e.isTrusted,e.target.id,active()]),{capture:true,passive:true});return true})()`);
 const rows=[];
 if(mode==='mouse'){
   async function action(name,type,x,y,buttons=0){
     if(type==='js'){
       await evalJS("b.click();true");
     }else await page.send('Input.dispatchMouseEvent',{type,x,y,button:type==='mouseMoved'?'none':'left',buttons,clickCount:type==='mouseMoved'?0:1});
     for(const ms of [0,70,160]){
       await sleep(ms);
       rows.push([name,ms,...await evalJS('[active(),getComputedStyle(signal).backgroundColor,events.splice(0)]')]);
     }
   }
   await action('press','mousePressed',55,42,1);
   await action('release','mouseReleased',55,42);
   await action('js','js');
   await action('press2','mousePressed',55,42,1);
   await action('out','mouseMoved',270,148,1);
   await action('return','mouseMoved',55,42,1);
   await action('release2','mouseReleased',55,42);
   await action('disabled','mousePressed',55,146,1);
   await action('disabledRelease','mouseReleased',55,146);
   await sleep(450);
 }else{
   async function action(name,cmd,...touchPoints){
     await page.send('Input.dispatchTouchEvent',{type:'touch'+cmd,touchPoints});
     const t=performance.now(),after=[0,60,110,160,240,400];
     for(const ms of after){
       await sleep(Math.max(0,ms-(performance.now()-t)));
       rows.push([name,Math.round(performance.now()-t),...await evalJS('[active(),getComputedStyle(signal).backgroundColor,events.splice(0)]')]);
     }
   }
   const a={id:1,x:60,y:45},b={id:1,x:60,y:140},second={...a,x:108,id:2};
   if(mode==='variants'){
     for(const [label,height,touchAction] of [['scroll','1700px','auto'],['short','auto','auto'],['none','1700px','none'],['shortNone','auto','none']]){
       await evalJS('document.body.style.height='+JSON.stringify(height)+';document.body.style.touchAction='+JSON.stringify(touchAction)+';true');
       await sleep(95);
       for(const n of [1,2]){
         await action(label+n+'Down','Start',a);
         await action(label+n+'Up','End');
       }
     }
   }else{
     await action('down','Start',a);await action('up','End');
     await action('disabled','Start',b);await action('disabled up','End');
     await action('before cancel','Start',a);await action('cancel','Cancel');
     await action('before second','Start',a);await action('two','Start',a,second);await action('two end','End');
     await action('before drag','Start',a);await action('drag','Move',{...a,y:148});await action('leave','End');
   }
 }
 return {product:browserVersion.product,browserHash,html,rows};
}});
console.log(JSON.stringify(captureResult,null,2));
