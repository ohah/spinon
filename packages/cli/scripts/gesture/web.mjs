import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';

const [base,bin,folder]=process.argv.slice(2);
const out=resolve(folder);
mkdirSync(out,{mode:0o700});
const load=name=>readFileSync(join(base,'web',name));
const {data}=JSON.parse(readFileSync(join(base,'web.json')));
for(const f of data.files)assert.equal(digest(load(f.name)),f.sha256);
const server=createServer((req,res)=>{
  if(req.url==='/')res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(load('index.html'));
  else if(req.url==='/app.js')res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
  else res.writeHead(404).end();
});
server.listen(0,'127.0.0.1');
await once(server,'listening');
// 전용 프로필과 부모 프로세스만 접근하는 파이프를 사용한다.
const {PATH,HOME,USER,TMPDIR}=process.env;
const chrome=spawn(bin,['--headless','--disable-background-networking','--disable-sync',
  '--no-first-run','--no-default-browser-check','--remote-debugging-pipe','--user-data-dir='+join(out,'profile'),'about:blank'],
  {env:{PATH,HOME,USER,TMPDIR},stdio:['ignore','ignore','ignore','pipe','pipe']});
const done=once(chrome,'exit');
const pending=new Map();
let sequence=0,buffer='';
chrome.stdio[4].setEncoding('utf8').on('data',part=>{
  const messages=(buffer+part).split('\0');
  buffer=messages.pop();
  for(const message of messages){
    const {id,result,error}=JSON.parse(message);
    if(id)pending.get(id)?.(result,error);
  }
});
function call(method,params={},sessionId){
  return new Promise((resolve,reject)=>{
    const id=++sequence;
    const timeout=setTimeout(()=>{pending.delete(id);reject(new Error(method));},15000);
    pending.set(id,(result,error)=>{
      pending.delete(id);
      clearTimeout(timeout);
      if(error)reject(new Error(error.message));
      else resolve(result);
    });
    chrome.stdio[3].write(JSON.stringify({id,method,params,sessionId})+'\0');
  });
}
const records=[];
try{
  const {product}=await call('Browser.getVersion');
  for(const test of ['cancel','replace']){
    const {targetId}=await call('Target.createTarget',{url:'about:blank'});
    const {sessionId}=await call('Target.attachToTarget',{targetId,flatten:true});
    const send=(method,args)=>call(method,args,sessionId);
    const evaluate=async expression=>{
      const {result,exceptionDetails}=await send('Runtime.evaluate',{expression,returnByValue:true});
      assert.ok(!exceptionDetails);
      return result.value;
    };
    await send('Emulation.setDeviceMetricsOverride',{width:402,height:874,deviceScaleFactor:1,mobile:true});
    await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
    await send('Page.navigate',{url:'http://127.0.0.1:'+server.address().port+'/'});
    await sleep(500);
    const point=await evaluate(`(()=>{
      window.trace=[];
      for(const type of ['touchstart','touchmove','touchend','touchcancel','click'])
        document.addEventListener(type,e=>trace.push([type,e.isTrusted,e.touches?.length??0,
          e.target.textContent.slice(0,5),document.querySelectorAll('p')[2].textContent]),true);
      const {x,y,width,height}=document.querySelector('button').getBoundingClientRect();
      return {id:1,x:x+width/2,y:y+height/2};
    })()`);
    async function capture(action){
      await sleep(150);
      const entry=await evaluate(`({lines:[...document.querySelectorAll('p,button')].map(e=>e.textContent),events:trace.splice(0)})`);
      records.push({action,...entry});
      console.log(action,entry.lines.join(' '),entry.events.map(e=>e[0]).join(' '));
      writeFileSync(join(out,action+'.png'),Buffer.from((await send('Page.captureScreenshot')).data,'base64'));
    }
    const touch=(type,...touchPoints)=>send('Input.dispatchTouchEvent',{type:'touch'+type,touchPoints});
    const tap=async ms=>{await touch('Start',point);await sleep(ms);await touch('End');};
    if(test==='cancel'){
      await touch('Start',point);
      await touch('Move',{...point,y:point.y-110});
      await touch('Cancel');
      await capture('pan');
      await touch('Start',point);
      await touch('Start',point,{...point,id:2,x:point.x+60});
      await touch('End');
      await capture('two');
    }else{
      await tap(50);
      await capture('first');
      await sleep(500);
      await tap(180);
      await capture('during');
      await sleep(4500);
      await capture('ready');
      await tap(180);
      await capture('fresh');
      await tap(50);
      await capture('removed');
    }
    await call('Target.closeTarget',{targetId});
  }
  writeFileSync(join(out,'web.json'),JSON.stringify({product,bundler:data.bundler,files:data.files,records},null,2)+'\n');
} finally {
  server.close();
  if(chrome.exitCode===null)chrome.kill();
  await done;
}
