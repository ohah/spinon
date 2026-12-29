import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../../tools/css-reference/chromium-session.mjs';
import {build,matrix} from '../terminal/build.mjs';
import {input,scenarios} from './scenarios.mjs';

// 브라우저가 앱의 보호 처리기를 호출하기 전과 호출한 뒤의 도달 여부를 나눠 관찰한다.
function install(){
  const events=[];
  let revision=0;
  const types=['pointerdown','pointermove','pointerup','pointercancel','click'];
  const name=e=>e.closest('button')?.textContent;
  const count=()=>Number(document.querySelector('p').textContent);
  const hit=()=>name(document.elementFromPoint(201,150));
  let original;
  for(const type of types)window.addEventListener(type,event=>{
    performance.mark('spinon.event.'+events.length);
    events.push({revision,type,trusted:event.isTrusted,kind:event.pointerType,
      pointer:event.pointerId,primary:event.isPrimary,target:name(event.target),tag:event.target.localName,
      original:original.contains(event.target),count:count(),after:false});
  },true);
  window.begin=()=>{
    original=document.querySelector('button');
    new MutationObserver(()=>performance.mark('spinon.count.'+count()))
      .observe(document.querySelector('p'),{subtree:true,characterData:true,childList:true});
    for(const type of types)window.addEventListener(type,()=>{events.at(-1).after=true;},true);
  };
  window.scene=action=>new Promise(resolve=>requestAnimationFrame(()=>{
    if(action==='hideEnd')document.documentElement.style.setProperty('--first','none');
    if(action==='copyStart')original.replaceWith(original.cloneNode(true));
    ++revision;
    document.body.style.backgroundColor=revision%2?'#efffff':'#fff0ff';
    const buttons=[...document.querySelectorAll('button')];
    const view={revision,hit:hit(),original:buttons[0]===original,count:count(),
      bounds:buttons.map(button=>{
        const {x,y,width,height}=button.getBoundingClientRect();
        return [x,y,width,height];
      })};
    performance.mark('spinon.scene.'+revision);
    resolve(view);
  }));
  window.observed=()=>({events,count:count()});
}

const categories='-*,blink.user_timing,devtools.timeline,disabled-by-default-devtools.timeline.frame';
async function collect(page){
  const done=page.waitForEvent('Tracing.tracingComplete');
  await page.send('Tracing.end');
  const {dataLossOccurred,stream:handle,traceFormat,streamCompression}=await done;
  assert.equal(dataLossOccurred,false);
  assert.equal(traceFormat,'json');
  assert.equal(streamCompression,'none');
  let text='';
  try{
    for(;;){
      const {data,eof,base64Encoded}=await page.send('IO.read',{handle});
      assert.ok(!base64Encoded);
      text+=data;
      if(eof)break;
    }
  }finally{await page.send('IO.close',{handle});}
  // 경로와 다른 프로세스의 메타데이터를 저장하지 않는다. 연결 전 원본 레코드만 보존한다.
  const names=['AnimationFrame','AnimationFrame::Presentation','DrawFrame','EventTiming','EventDispatch'];
  const trace=JSON.parse(text).traceEvents.filter(e=>names.includes(e.name)||e.name.startsWith('spinon.'));
  return {dataLossOccurred,trace};
}

async function observe(page,file,test){
  const run=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});
    assert.equal(exceptionDetails,undefined);
    return result.value;
  };
  const describe=async selector=>{
    const {result}=await page.send('Runtime.evaluate',{expression:'document.querySelector('+JSON.stringify(selector)+')'});
    const {node}=await page.send('DOM.describeNode',{objectId:result.objectId});
    await page.send('Runtime.releaseObject',{objectId:result.objectId});
    return node.backendNodeId;
  };
  const ready=page.waitForEvent('Page.loadEventFired');
  const {frameId,loaderId}=await page.send('Page.navigate',{url:pathToFileURL(file).href+'?'+test});
  await ready;
  for(let n=0;n<100&&!await run('document.querySelectorAll("button").length===2');n++)await sleep(30);
  await run('begin()');
  const nodes=async()=>({A:await describe('button'),span:await describe('button span'),B:await describe('button:last-of-type')});
  const initial=await nodes();
  await sleep(250);
  await page.send('Tracing.start',{categories,transferMode:'ReturnAsStream'});
  const requests=[];
  for(const action of [...scenarios[test],'result']){
    const view=await run('scene('+JSON.stringify(action)+')');
    const targets=await nodes();
    await sleep(110);
    const command=action==='result'?null:input(action);
    let rejection=null;
    if(command){
      await run('performance.mark("spinon.send.'+view.revision+'");void 0');
      try{await page.send('Input.dispatchTouchEvent',command);}
      catch(error){
        if(!action.startsWith('extra'))throw error;
        rejection=error.message;
      }
    }
    requests.push({action,view,targets,command,rejection});
    // 첫 실행에서 탭 이후의 추가 그리기가 다음 요청과 겹쳤다. 다음 장면을 그리기 전에 기다린다.
    await sleep(['end','pan','cancel','hideEnd'].includes(action)?360:110);
  }
  return {test,frameId,loaderId,initial,requests,...await run('observed()'),...await collect(page)};
}

const [out,only]=process.argv.slice(2);
assert.ok(out);
const chromiumPath=await findChromiumExecutable();
const browserHash=await sha256File(chromiumPath);
mkdirSync(out,{mode:0o700});
for(const row of matrix.filter(r=>r.mode!=='original')){
  const name=[row.bundler,row.framework,row.mode].join('-');
  if(only&&name!==only)continue;
  const result=await build(row,async file=>{
    const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
      await page.send('Page.enable');
      await page.send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:true});
      await page.send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
      await page.send('Page.addScriptToEvaluateOnNewDocument',{source:'('+install.toString()+')()'});
      const sessions=[];
      for(const test of Object.keys(scenarios)){
        const record=await observe(page,file,test);
        sessions.push(record);
        console.log(name,test,record.count,record.events.map(e=>e.type).join(' '),record.trace.length);
      }
      return {product:browserVersion.product,browserHash,sessions};
    }});
    return captureResult;
  });
  writeFileSync(join(out,name+'.json'),JSON.stringify(result)+'\n',{flag:'wx'});
}
