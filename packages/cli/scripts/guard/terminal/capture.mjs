import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../../tools/css-reference/chromium-session.mjs';
import {build,matrix} from './build.mjs';

const [out,group]=process.argv.slice(2);
assert.ok(out&&['original','current'].includes(group));
mkdirSync(out);
const chromiumPath=await findChromiumExecutable();
const browserHash=await sha256File(chromiumPath);

async function inspect(page,file){
  const evaluate=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
    assert.equal(exceptionDetails,undefined);
    return result.value;
  };
  await page.send('Page.navigate',{url:pathToFileURL(file).href});
  for(let n=0;n<100&&!await evaluate('document.querySelectorAll("button").length===2');n++)await sleep(30);
  const box=await evaluate(`(()=>{
    window.log=[];
    const target=node=>node.closest?.('button')?.textContent;
    for(const type of ['pointerdown','pointerup','pointercancel','click']){
      window.addEventListener(type,e=>log.push([e.type,e.isTrusted,e.pointerType,e.pointerId,e.isPrimary,target(e.target)]),true);
    }
    const first=document.querySelector('button');
    const {x,y,width,height}=first.getBoundingClientRect();
    return [x,y,width,height,innerWidth,innerHeight,devicePixelRatio];
  })()`);
  assert.deepEqual(box,[101,100,200,100,402,874,1]);
  const point={id:1,x:201,y:150};
  const second={...point,id:2,x:231};
  const rows=[];
  const send=(type,...touchPoints)=>page.send('Input.dispatchTouchEvent',{type:'touch'+type,touchPoints});
  async function step(action,fn,extra=false){
    let rejection=null;
    try{await fn();}catch(error){
      if(!extra)throw error;
      rejection=error.message;
    }
    await sleep(75);
    const state=await evaluate(`({
      count:document.querySelector('p').textContent,
      hit:document.elementFromPoint(201,150).closest('button').textContent,
      events:log.splice(0)
    })`);
    rows.push({action,rejection,...state});
  }
  const start=()=>send('Start',point);
  const end=()=>send('End');
  const tap=async()=>{await start();await end();};
  await step('cancel',async()=>{await start();await send('Cancel');});
  await step('moveAfterCancel',()=>send('Move',{...point,x:170}),true);
  await step('endAfterCancel',end,true);
  await step('two',async()=>{await start();await send('Start',point,second);await end();});
  await step('tap',tap);
  await step('duplicateEnd',end,true);
  await step('fresh',tap);
  await step('held',async()=>{
    await start();
    await evaluate("document.documentElement.style.setProperty('--first','none')");
  });
  await step('retarget',end);
  await step('next',tap);
  return {box,rows};
}

// 별도 문서에서만 등록 콜백을 꺼내 직접 호출한다. 아래 객체를 DOM 이벤트로 전송하지 않는다.
async function controls(page,file){
  await page.send('Page.addScriptToEvaluateOnNewDocument',{source:`{
    const original=window.addEventListener;
    window.handlers={};
    window.addEventListener=function(type,fn,capture){
      if(capture===true&&['pointerdown','pointercancel','click'].includes(type)){
        (handlers[type]??=[]).push(fn);
      }
      return original.apply(this,arguments);
    };
  }`});
  await page.send('Page.navigate',{url:pathToFileURL(file).href+'?controls'});
  const evalPage=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
    assert.equal(exceptionDetails,undefined);
    return result.value;
  };
  for(let i=0;i<100&&!await evalPage('!!window.handlers&&document.querySelectorAll("button").length===2');i++)await sleep(30);
  return evalPage(`(()=>{
    const [a,b]=document.querySelectorAll('button');
    const rows=[];
    for(const type of ['pointerdown','pointercancel','click']){
      if(handlers[type]?.length!==1)throw Error(type);
    }
    function run(type,id=7,target=a){
      const effects=[];
      handlers[type][0]({isTrusted:true,pointerType:'touch',pointerId:id,isPrimary:id===7,target,
        preventDefault(){effects.push('prevent')},stopImmediatePropagation(){effects.push('stop')}});
      return effects;
    }
    function click(name,id=7,target=a){
      rows.push([name,id,target.textContent,run('click',id,target)]);
    }
    run('pointerdown');run('pointercancel');click('canceled');click('late');
    run('pointerdown');click('accepted');click('duplicate');
    run('pointerdown');click('other',7,b);click('otherAgain',7,b);
    run('pointerdown');run('pointerdown',8,b);click('second',8,b);click('primary');
    run('pointerdown');click('reused');
    return rows;
  })()`);
}

for(const row of matrix.filter(x=>(x.mode==='original')===(group==='original'))){
  const result=await build(row,async file=>{
    const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
      await page.send('Page.enable');
      await page.send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:true});
      await page.send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
      const live=await inspect(page,file);
      const injected=row.mode==='browser'?null:await controls(page,file);
      return {product:browserVersion.product,browserHash,live,injected};
    }});
    return captureResult;
  });
  const name=[row.bundler,row.framework,row.mode].join('-');
  writeFileSync(join(out,name+'.json'),JSON.stringify(result,null,2)+'\n',{flag:'wx'});
  console.log(name,result.live.rows.map(s=>s.count).join(' '));
}
