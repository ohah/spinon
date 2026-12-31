// 개발 서버에서 열린 웹과 전용 Chrome 세션만 사용한다.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {browserSession} from '../browser-session.mjs';
import {on,once} from 'node:events';
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';

const [bin,dest]=process.argv.slice(2);
const root=resolve(dest);
mkdirSync(root,{mode:0o700});
async function touch(url,browser,signal){
  const endpoint=(await browser('get','cdp-url')).trim();
  assert.equal(new URL(endpoint).hostname,'127.0.0.1');
  const ws=new WebSocket(endpoint);
  let id=0;
  const deadline=()=>AbortSignal.any([signal,AbortSignal.timeout(12000)]);
  async function send(method,params={},sessionId){
    signal.throwIfAborted();
    const n=++id;
    ws.send(JSON.stringify({id:n,method,params,sessionId}));
    for await(const [event] of on(ws,'message',{signal:deadline()})){
      const message=JSON.parse(event.data);
      if(message.id!==n)continue;
      if(message.error)throw Error(method+' failed');
      return message.result;
    }
  }
  try{
    await once(ws,'open',{signal:deadline()});
    const {product}=await send('Browser.getVersion');
    const {targetInfos}=await send('Target.getTargets');
    const matches=targetInfos.filter(t=>t.type==='page'&&t.url===url);
    assert.equal(matches.length,1);
    const {sessionId}=await send('Target.attachToTarget',{targetId:matches[0].targetId,flatten:true});
    const page=(method,args)=>send(method,args,sessionId);
    async function evaluate(expression){
      const {result,exceptionDetails}=await page('Runtime.evaluate',{expression,returnByValue:true});
      assert.equal(exceptionDetails,undefined);
      return result.value;
    }
    await page('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
    const point=await evaluate(`(()=>{
      const {x,y,width,height}=document.querySelector('button').getBoundingClientRect();
      window.buttonEvents=[];
      for(const kind of ['pointerdown','click'])document.addEventListener(kind,event=>{
        const button=event.target.closest('button');
        if(button)window.buttonEvents.push([kind,event.pointerType,event.isTrusted,button.innerText]);
      },true);
      return {x:x+width/2,y:y+height/2,id:1};
    })()`);
    const rows=[];
    for(const ms of [50,180]){
      await page('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[point]});
      const start=await evaluate("window.pressed=document.querySelector('button');document.querySelectorAll('p')[2].innerText");
      await sleep(ms,undefined,{signal});
      const replaced=await evaluate("window.pressed!==document.querySelector('button')");
      await page('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
      await sleep(230,undefined,{signal});
      const result=await evaluate("({lines:[...document.querySelectorAll('p')].map(x=>x.innerText), events:window.buttonEvents.splice(0)})");
      rows.push({start,replaced,...result});
    }
    return {product,rows};
  }finally{ws.close();}
}
async function run(bundler,chunks,setting){
  const dir=join(root,bundler+'-'+(chunks?'chunks':'single')+'-'+setting);
  mkdirSync(dir);
  const config=JSON.parse(readFileSync('packages/cli/scripts/gesture/spinon.json'));
  if(setting==='browser')config.webButtonTaps=setting;
  writeFileSync(join(dir,'spinon.json'),JSON.stringify(config));
  for(const name of ['App.jsx','App.css'])writeFileSync(join(dir,name),readFileSync('packages/cli/scripts/gesture/'+name));
  let child,done,url;
  async function start(signal){
    child=spawn(process.execPath,['packages/cli/src/main.mjs','dev','--project',dir,
      '--platform','web','--bundler',bundler,...(chunks?['--chunks']:[]),'--json'],{stdio:['ignore','pipe','inherit']});
    let failure;
    done=once(child,'exit').catch(error=>{failure=error;});
    createInterface({input:child.stdout}).on('line',line=>{
      // 비동기 콜백에서 던지면 서버와 세션 정리를 건너뛴다.
      try{
        const event=JSON.parse(line).data;
        if(event?.type==='ready')url=event.url;
      }catch(error){failure=error;}
    });
    for(let i=0;i<300&&!url&&!failure&&child.exitCode===null&&child.signalCode===null;i++){
      await sleep(70,undefined,{signal});
    }
    if(failure)throw failure;
    assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/$/);
    return ['--executable-path',bin,'open',url];
  }
  async function stop(){
    if(!child)return;
    if(child.exitCode===null&&child.signalCode===null)child.kill('SIGTERM');
    await done;
  }
  await browserSession('spinon-buttons',start,async(browser,{signal})=>{
    await browser('wait','button');
    const tree=await browser('snapshot','-i');
    assert.match(tree,/button.*처음/);
    const result=await touch(url,browser,signal);
    const [a,b]=result.rows;
    const meta={bundler,chunks,setting,...result};
    writeFileSync(join(dir,'tap.json'),JSON.stringify(meta,null,2)+'\n');
    console.log(bundler,chunks,setting,a.lines[1],b.lines[1],b.replaced,b.events.length);
    assert.equal(a.start,'대상 0');
    assert(!a.replaced&&b.replaced);
    assert.equal(a.lines[1],'호출 1 0 0');
    assert.equal(b.lines[1],setting==='browser'?'호출 1 1 0':'호출 1 0 0');
    assert.deepEqual(a.events,[['pointerdown','touch',true,'처음'],['click','touch',true,'처음']]);
    assert.deepEqual(b.events,[['pointerdown','touch',true,'교체'],...(setting==='browser'?[['click','touch',true,'교체']]:[])]);
  },[stop]);
}
for(const bundler of ['vite','rspack'])for(const chunks of [false,true])for(const setting of ['default','browser'])
  await run(bundler,chunks,setting);
