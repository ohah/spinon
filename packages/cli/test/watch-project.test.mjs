import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from 'node:fs';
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
  await edit('change',()=>writeFileSync(key,'bb'));
  await edit('unlink',()=>rmSync(key));
  await edit('add',()=>writeFileSync(key,'cc'));
  assert.ok(seen.every(([,file])=>file===key));
  await server.close();
  const length=seen.length;
  writeFileSync(key,'dd');
  await sleep(550);
  assert.equal(seen.length,length);
});
