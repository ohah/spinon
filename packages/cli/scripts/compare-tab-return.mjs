// 전용 세션마다 화면 상태가 바뀌는 순서와 탭 명령별 경과 시간(ms)을 남긴다.
import {localBrowser} from './browser-session.mjs';
import {createServer} from 'node:http';
import {setTimeout as delay} from 'node:timers/promises';
import assert from 'node:assert/strict';

for(const method of ['switch','close','close','switch','switch','close']){
 const server=createServer((req,res)=>res.writeHead(200,{'Content-Type':'text/html'}).end(
   '<!doctype html><title>resume</title><p>home</p><script>window.states=[document.visibilityState];'+
   'document.addEventListener("visibilitychange",()=>states.push(document.visibilityState));</script>'));
 const record={method};
 const time=async(name,task)=>{
   record.phase=name;
   const begin=performance.now();
   try{return await task()}finally{record[name]=Math.round(performance.now()-begin)}
 };
 try{
   await localBrowser('spinon-linktest',server,'/',async agent=>{
     assert.deepEqual(JSON.parse(await agent('eval','window.states')),['visible']);
     await time('new',()=>agent('tab','new','about:blank'));
     await delay(400);
     await time('back',()=>method==='close'?agent('tab','close'):agent('tab','t1'));
     record.states=JSON.parse(await time('check',()=>agent('eval','window.states')));
     assert.deepEqual(record.states,['visible','hidden','visible']);
     record.phase='done';
   });
 }catch(e){record.failure=e.code??e.signal??e.name;process.exitCode=1;}
 console.log(JSON.stringify(record));
}
