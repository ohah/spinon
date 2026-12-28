// 별도 Node 프로세스에서만 첫 폴링 등록을 늦춘다. 실제 Vite의 add 핸들러에서 다시 쓴다.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {watchProject} from '../../src/watch-project.mjs';

const delayed=process.argv[2]==='delayed';
const work=fs.mkdtempSync(join(tmpdir(),'spinon-first-sample-'));
const project=join(work,'app');
const sub=join(project,'src');
fs.mkdirSync(sub,{recursive:true});
fs.writeFileSync(join(sub,'Ready.jsx'),'ok');
const input=join(sub,'Input.jsx'),quiet=join(sub,'Quiet.jsx'),closed=join(sub,'Closed.jsx');
const watch=fs.watchFile;
const events=[];
let pending,started;
const metadata=()=>{const {size,mtimeMs,ino}=fs.statSync(input);return {size,mtimeMs,ino};};
let first,second;
if(delayed)fs.watchFile=function(file,...args){
  if(file!==input)return watch.call(this,file,...args);
  assert.equal(pending,undefined);
  pending=()=>{
    started=metadata();
    watch.call(this,file,...args);
  };
};
let server;
try {
  server=await watchProject(project,work,file=>file.endsWith('.jsx'),(event,file)=>{
    events.push([event,file.split('/').at(-1)]);
    if(file===input&&event==='add'&&!first){
      first=metadata();
      fs.writeFileSync(input,'bb');
      const changed=new Date(first.mtimeMs+1000);
      fs.utimesSync(input,changed,changed);
      second=metadata();
      if(delayed)pending();
    }
  });
  async function until(ready){
    for(let i=0;i<200&&!ready();i++)await sleep(25);
    assert.ok(ready(),JSON.stringify(events));
  }
  await until(()=>server.watcher.getWatched()[sub]?.includes('Ready.jsx'));
  fs.writeFileSync(input,'aa');
  fs.writeFileSync(quiet,'xx');
  await until(()=>second&&events.some(([e,f])=>e==='add'&&f==='Quiet.jsx'));
  assert.ok(first.size===second.size&&first.ino===second.ino&&first.mtimeMs<second.mtimeMs);
  if(delayed)assert.deepEqual(started,second);
  await sleep(1500);
  const count=events.filter(([e,f])=>e==='change'&&f==='Input.jsx').length;
  fs.writeFileSync(closed,'xx');
  await until(()=>events.some(([e,f])=>e==='add'&&f==='Closed.jsx'));
  fs.writeFileSync(closed,'yy');
  const size=events.length;
  await server.close();
  await sleep(600);
  console.log(JSON.stringify({delayed,events,count,sameBytes:first.size===second.size,
    timeAdvanced:first.mtimeMs<second.mtimeMs,registeredAfterWrite:delayed&&started.mtimeMs===second.mtimeMs}));
  assert.equal(count,1);
  assert.equal(events.length,size);
  assert.equal(events.filter(([e,f])=>e==='change'&&f==='Quiet.jsx').length,0);
}finally{
  fs.watchFile=watch;
  await server?.close();
  fs.rmSync(work,{recursive:true,force:true});
}
