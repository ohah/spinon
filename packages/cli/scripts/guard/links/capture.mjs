import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../../tools/css-reference/chromium-session.mjs';
import {build,matrix} from './build.mjs';

const [out]=process.argv.slice(2);
assert.ok(out);
mkdirSync(out);
const chromiumPath=await findChromiumExecutable();
const browserHash=await sha256File(chromiumPath);
const cases=[
  ['button','button'],['first','first'],['button','second'],['first','second'],['first','same'],
  ['text','second'],['first','button'],['first','first','href'],['first','first','remove'],['first','first','child'],
  ['first','second','cancel'],['second','second'],
];

async function inspect(page,file){
  const evaluate=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
    assert.equal(exceptionDetails,undefined);
    return result.value;
  };
  await page.send('Page.enable');
  await page.send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:true});
  await page.send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
  // 앱보다 먼저 원래 이벤트를 관찰하고 전달이 끝난 뒤 취소 상태를 읽는다.
  await page.send('Page.addScriptToEvaluateOnNewDocument',{source:`
    window.trace=[];
    window.targetOf=node=>node.closest?.('a,button,#text')?.id;
    for(const type of ['pointerdown','pointerup','pointercancel','click']){
      addEventListener(type,e=>trace.push([e,targetOf(e.target)]),true);
    }
  `});
  await page.send('Page.navigate',{url:pathToFileURL(file).href});
  for(let i=0;i<100&&!await evaluate("!!document.querySelector('#second')");i++)await sleep(30);
  const point={x:201,y:150,id:1};
  const show=async(id,change,reset)=>evaluate(`(async()=>{
    const selected=document.getElementById('${id}');
    if(${reset}){
      location.hash='';
      document.getElementById('first').setAttribute('href','#one');
      window.startItem=selected;
      window.startChild=selected.firstChild;
      trace.length=0;
    }
    for(const el of document.querySelectorAll('button,a,#text'))el.style.display=el===selected?'block':'none';
    if('${change}'==='href')selected.setAttribute('href','#changed');
    if('${change}'==='remove')selected.removeAttribute('href');
    if('${change}'==='child')selected.firstChild.replaceWith(selected.firstChild.cloneNode(true));
    await new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done())));
    const hit=document.elementFromPoint(201,150);
    return [targetOf(hit),selected.getAttribute('href'),selected===startItem,selected.firstChild===startChild];
  })()`);
  const rows=[];
  for(const [from,to,action='tap'] of cases){
    const before=await show(from,'',true);
    assert.equal(before[0],from);
    await page.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[point]});
    const after=await show(to,action,false);
    assert.equal(after[0],to);
    await page.send('Input.dispatchTouchEvent',{type:action==='cancel'?'touchCancel':'touchEnd',touchPoints:[]});
    await sleep(85);
    const result=await evaluate(`({
      events:trace.map(([e,id])=>[e.type,e.pointerId,e.pointerType,e.isTrusted,id,e.defaultPrevented]),
      count:Number(document.querySelector('p').textContent),hash:location.hash
    })`);
    rows.push({before,after,action,...result});
  }
  return rows;
}

for(const row of matrix){
  const result=await build(row,async file=>{
    const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
      try{
        return {product:browserVersion.product,browserHash,rows:await inspect(page,file)};
      }finally{
        // 전용 브라우저가 먼저 종료하도록 요청한다. 공통 도구가 프로세스 그룹의 소멸을 확인한다.
        await page.send('Browser.close');
        await sleep(350);
      }
    }});
    return captureResult;
  });
  const name=[row.bundler,row.framework,row.mode].join('-');
  writeFileSync(join(out,name+'.json'),JSON.stringify(result,null,2)+'\n',{flag:'wx'});
  console.log(name,result.rows.map(r=>r.count).join(' '));
}
