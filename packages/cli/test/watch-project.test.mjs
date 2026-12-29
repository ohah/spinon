import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';
import {watchOptions,watchProject} from '../src/watch-project.mjs';

const accept=file=>file.endsWith('.jsx');

test('macOS 프로젝트 입력만 폴링하고 명시한 감시 설정을 보존한다',()=>{
  for(const platform of ['linux','win32'])assert.equal(watchOptions(accept,platform,{}),undefined);
  for(const value of ['0','false','1','true']){
    assert.equal(watchOptions(accept,'darwin',{CHOKIDAR_USEPOLLING:value}),undefined);
  }
  const options=watchOptions(accept,'darwin',{});
  assert.equal(options.usePolling,true);
  assert.equal(options.interval,250);
  assert.equal(options.binaryInterval,250);
  assert.equal(options.ignored('folder'),false);
  assert.equal(options.ignored('folder',{isFile:()=>false}),false);
  assert.equal(options.ignored('src/App.jsx',{isFile:()=>true}),false);
  assert.equal(options.ignored('notes.md',{isFile:()=>true}),true);
});

test('하위 입력의 생성과 같은 길이 변경, 삭제와 복원을 감지하고 닫은 뒤 멈춘다',async t=>{
  const work=mkdtempSync(join(tmpdir(),'spinon-watch-'));
  const project=join(work,'app');
  const sub=join(project,'src');
  const key=join(sub,'Input.jsx');
  const marker=join(sub,'Ready.jsx');
  const seen=[];
  mkdirSync(sub,{recursive:true});
  writeFileSync(marker,'ok');
  const server=await watchProject(project,work,accept,(event,file)=>seen.push([event,file]));
  t.after(async()=>{
    await server.close();
    rmSync(work,{recursive:true,force:true});
  });
  async function until(check){
    const expiry=Date.now()+10000;
    while(!check()&&Date.now()<expiry)await sleep(35);
    assert.ok(check(),JSON.stringify(seen));
  }
  await until(()=>server.watcher.getWatched()[sub]?.includes('Ready.jsx'));
  async function edit(type,write){
    const index=seen.length;
    write();
    await until(()=>seen.slice(index).some(([event,file])=>event===type&&file===key));
  }
  writeFileSync(join(sub,'notes.md'),'기타');
  await edit('add',()=>writeFileSync(key,'aa'));
  await edit('change',()=>{
    const before=statSync(key);
    writeFileSync(key,'bb');
    // 초 단위로 시간을 기록하는 볼륨에서도 같은 길이에 수정 시각이 다른 입력을 만든다.
    if(statSync(key).mtimeMs===before.mtimeMs){
      const next=new Date(before.mtimeMs+1000);
      utimesSync(key,next,next);
    }
    assert.equal(statSync(key).size,before.size);
    assert.notEqual(statSync(key).mtimeMs,before.mtimeMs);
  });
  await edit('unlink',()=>rmSync(key));
  await edit('add',()=>writeFileSync(key,'cc'));
  assert.ok(seen.every(([,file])=>file===key));
  await server.close();
  const length=seen.length;
  writeFileSync(key,'dd');
  await sleep(550);
  assert.equal(seen.length,length);
});

test('첫 폴링 등록보다 앞선 같은 크기의 변경을 한 번만 전달한다',{skip:process.platform!=='darwin'},()=>{
  const script=fileURLToPath(new URL('./fixtures/watch-first-sample.mjs',import.meta.url));
  const env={...process.env};
  delete env.CHOKIDAR_USEPOLLING;
  delete env.CHOKIDAR_INTERVAL;
  const run=spawnSync(process.execPath,[script,'delayed'],{env,encoding:'utf8',timeout:15000});
  assert.ifError(run.error);
  assert.equal(run.status,0,run.stderr+run.stdout);
  const result=JSON.parse(run.stdout);
  assert.equal(result.count,1);
  assert.ok(result.registeredAfterWrite);
});

test('후속 확인과 같은 알림만 합치고 삭제 또는 종료한 대기는 취소한다',{
  skip:process.platform!=='darwin'||process.env.CHOKIDAR_USEPOLLING!==undefined,
},async t=>{
  const work=mkdtempSync(join(tmpdir(),'spinon-watch-late-'));
  const project=join(work,'app');
  mkdirSync(project);
  const seen=[];
  const server=await watchProject(project,work,accept,(...args)=>seen.push(args));
  t.after(async()=>{
    await server.close();
    rmSync(work,{recursive:true,force:true});
  });
  // 프로젝트 밖의 실제 파일로 통지 순서만 직접 제어한다.
  const input=join(work,'Late.jsx'),removed=join(work,'Removed.jsx');
  const emit=(event,file)=>server.watcher.emit('all',event,file,event==='unlink'?undefined:statSync(file));
  for(const file of [input,removed]){
    writeFileSync(file,'a');
    emit('add',file);
    writeFileSync(file,'bb');
  }
  emit('unlink',removed);
  for(let i=0;i<200&&seen.length<4;i++)await sleep(25);
  assert.deepEqual(seen,[['add',input],['add',removed],['unlink',removed],['change',input]]);
  emit('change',input);
  assert.equal(seen.length,4);
  writeFileSync(input,'ccc');
  emit('change',input);
  assert.deepEqual(seen.slice(4),[['change',input]]);
  emit('add',removed);
  writeFileSync(removed,'cccc');
  await server.close();
  await sleep(550);
  assert.deepEqual(seen.slice(5),[['add',removed]]);
});
