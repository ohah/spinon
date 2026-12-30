import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { storeCheck } from '../../../spikes/js-compat/ota-store.mjs';

const hash=bytes=>createHash('sha256').update(bytes).digest('hex');

test('기기 정리 전후의 공유 객체, 남은 바이트와 삭제량을 각각 확인한다',async t=>{
  const root=await mkdtemp(join(tmpdir(),'spinon-ota-store-'));
  t.after(()=>rm(root,{recursive:true,force:true}));
  const persist=join(root,'persist');
  for(const group of ['graphs','objects']) await mkdir(join(persist,group),{recursive:true});
  const sizes={};
  for(const [id,content] of Object.entries({A:'a',B:'ab',C:'bc',D:'de',E:'be',F:'f'})) {
    const dir=join(root,id,'objects');
    await mkdir(dir,{recursive:true});
    const objects=[];
    for(const byte of content) {
      objects.push({id:'sha256:'+hash(byte),sizeBytes:1});
      await writeFile(join(dir,hash(byte)),byte);
    }
    const body=JSON.stringify({snapshotId:id,objects});
    sizes[id]=Buffer.byteLength(body);
    await writeFile(join(root,id,'manifest.json'),body);
    if(id==='B'||id==='E') await writeFile(join(persist,'graphs',hash(body)),body);
  }
  const path=byte=>join(persist,'objects',hash(byte));
  for(const byte of 'abe') await writeFile(path(byte),byte);
  const check=await storeCheck(root);
  const empty='reclaimed graphs=0 objects=0 logical=0';
  // C의 b와 D의 e는 각각 B와 E가 참조한다.
  const release=n=>'reclaimed graphs=1 objects=1 logical='+n;
  const output=[empty,empty,release(sizes.C+1),release(sizes.D+1)].join('\n');
  const verify=(text=output)=>check(persist,'prepare',text);
  assert.deepEqual(await verify(),{stage:'prepare',versions:['B','E'],files:5,bytes:sizes.B+sizes.E+3});
  for(const bad of [output+'\n'+empty,output.replace('objects=1','objects=2'),output.replace('logical=0','logical=1')]) {
    await assert.rejects(verify(bad),assert.AssertionError);
  }
  await writeFile(path('c'),'c');
  await assert.rejects(verify(),assert.AssertionError);
  await rm(path('c'));
  await rm(path('b'));
  await assert.rejects(verify(),assert.AssertionError);
  await writeFile(path('b'),'x');
  await assert.rejects(verify(),assert.AssertionError);
  await writeFile(path('b'),'b');
  await assert.rejects(check(persist,'online',''),assert.AssertionError);
});

test('폴더와 스트림 보관 기록에서 B와 E의 보존량이 다음 삭제량과 일치한다',async ()=>{
  const dir=new URL('../../../spec/internal/evidence/d04-reclaim-check-2026-12-30/',import.meta.url);
  const modes=[];
  for(const mode of ['folder','stream']) {
    const raw=await readFile(new URL(mode+'.log',dir),'utf8');
    const groups=raw.trimEnd().split(/\n(?=react=\{)/);
    assert.equal(groups.length,4);
    const records=[];
    for(const [index,group] of groups.entries()) {
      const lines=group.split('\n');
      const {tool,platform}=JSON.parse(lines[0].slice('react='.length));
      assert.equal(tool,index<2?'vite':'rspack');
      assert.equal(platform,index%2===0?'ios':'android');
      const stored=lines.filter(line=>line.startsWith('stored=')).map(line=>JSON.parse(line.slice(7)));
      assert.deepEqual(stored.map(v=>v.stage),['prepare','restart','report-state','online']);
      const [before,after]=stored;
      assert.deepEqual(before.versions,['B','E']);
      assert.equal(before.files,tool==='vite'?5:6);
      assert.ok(Number.isSafeInteger(before.bytes)&&before.bytes>0);
      assert.deepEqual(after.versions,['F']);
      assert.equal(after.files,7);
      assert.ok(Number.isSafeInteger(after.bytes)&&after.bytes>0);
      for(const row of stored.slice(2)) assert.deepEqual(row,{...after,stage:row.stage});
      const deleted=lines.filter(line=>line.startsWith('reclaimed '));
      assert.equal(deleted.length,5);
      assert.deepEqual(deleted.slice(0,2),Array(2).fill('reclaimed graphs=0 objects=0 logical=0'));
      for(const row of deleted.slice(2,4)) assert.match(row,/^reclaimed graphs=1 objects=1 logical=[1-9][0-9]*$/);
      assert.equal(deleted[4],`reclaimed graphs=2 objects=${before.files-2} logical=${before.bytes}`);
      records.push({tool,platform,stored,deleted});
    }
    modes.push(records);
  }
  assert.deepEqual(modes[0],modes[1]);
});
