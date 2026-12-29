// 개발 서버에서 열린 웹과 전용 Chrome 세션만 사용한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {once} from 'node:events';
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';

const [bin,dest]=process.argv.slice(2);
const root=resolve(dest);
mkdirSync(root,{mode:0o700});
const session='spinon-buttons-'+randomUUID();
const {PATH,USER,HOME,TMPDIR}=process.env;
const browser=(...args)=>execFileSync('agent-browser',['--session',session,...args],{encoding:'utf8',
  env:{PATH,USER,HOME,TMPDIR,AGENT_BROWSER_EXECUTABLE_PATH:bin},timeout:30000,stdio:'pipe'}).trim();
async function touch(url){
  const endpoint=browser('get','cdp-url');
  assert.equal(new URL(endpoint).hostname,'127.0.0.1');
  const ws=new WebSocket(endpoint);
  await once(ws,'open');
  let id=0;
  async function send(method,params={},sessionId){
    const n=++id;
    const response=new Promise((ok,fail)=>{
      const timer=setTimeout(()=>fail(Error(method)),12000);
      function receive(e){
        const message=JSON.parse(e.data);
        if(message.id!==n)return;
        clearTimeout(timer);
        ws.removeEventListener('message',receive);
        if(message.error)fail(Error(method+' failed'));
        else ok(message.result);
      }
      ws.addEventListener('message',receive);
    });
    ws.send(JSON.stringify({id:n,method,params,sessionId}));
    return response;
  }
  try{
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
      await sleep(ms);
      const replaced=await evaluate("window.pressed!==document.querySelector('button')");
      await page('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
      await sleep(230);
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
  const child=spawn(process.execPath,['packages/cli/src/main.mjs','dev','--project',dir,
    '--platform','web','--bundler',bundler,...(chunks?['--chunks']:[]),'--json'],{stdio:['ignore','pipe','inherit']});
  const done=once(child,'exit');
  const events=[];
  createInterface({input:child.stdout}).on('line',line=>events.push(JSON.parse(line).data));
  try{
    for(let i=0;i<300&&!events.some(e=>e?.type==='ready')&&child.exitCode===null;i++)await sleep(70);
    const {url}=events.find(e=>e?.type==='ready')??{};
    assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/$/);
    browser('open',url);
    browser('wait','button');
    const tree=browser('snapshot','-i');
    assert.match(tree,/button.*처음/);
    const result=await touch(url);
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
  }finally{
    if(child.exitCode===null&&child.signalCode===null)child.kill('SIGTERM');
    await done;
  }
}
try{
  for(const bundler of ['vite','rspack'])for(const chunks of [false,true])for(const setting of ['default','browser'])
    await run(bundler,chunks,setting);
}finally{browser('close');}
