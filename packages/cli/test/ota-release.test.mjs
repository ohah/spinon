import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import fs from 'node:fs/promises';
import {createHash,generateKeyPairSync,verify} from 'node:crypto';
import {mkdir,mkdtemp,readFile,rm,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import test from 'node:test';
import {signLocalUpdate} from '../src/ota-release.mjs';

async function setup(t) {
  const root=await mkdtemp(join(tmpdir(),'spinon-ota-'));
  t.after(()=>rm(root,{recursive:true,force:true}));
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  const base=join(root,'base'), directory=join(root,'next');
  for(const folder of [base,directory]) {
    await mkdir(folder);
    await writeFile(join(folder,'manifest.json'),JSON.stringify({
      graphSchemaVersion:1,applicationId:'app',runtimeId:'r',snapshotId:folder===base?'A':'B',
      target:{platform:'android',architecture:'arm64-v8a'},
    }));
  }
  return {publicKey,input:{base,directory,privateKey,channel:'alpha',keyId:'dev',
    sequence:9,rollbackExpiresAt:Math.floor(Date.now()/1000)+300,dataVersion:'db1'}};
}

test('서명이 원본 두 개와 복구 가능 순번을 묶고 같은 출력의 서명은 덮어쓰지 않는다',async t=>{
  const {publicKey,input}=await setup(t);
  const header=await signLocalUpdate(input);
  const body=await readFile(join(input.directory,'release.json'));
  const signature=await readFile(join(input.directory,'release.sig'));
  assert.deepEqual(header,JSON.parse(body));
  assert.equal(header.sequence,9);
  assert.equal(header.rollbackSequence,10);
  const hash=async dir=>createHash('sha256').update(await readFile(join(dir,'manifest.json'))).digest('hex');
  assert.equal(header.baseSha256,await hash(input.base));
  assert.equal(header.graphSha256,await hash(input.directory));
  assert.ok(verify(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),body]),publicKey,signature));
  await assert.rejects(signLocalUpdate({...input,sequence:12}),{code:'EEXIST'});
  assert.deepEqual(await readFile(join(input.directory,'release.json')),body);
});

test('서명 전에 다른 대상·과거 만료·잘못된 키·정수 범위를 거부한다',async t=>{
  const {publicKey,input}=await setup(t);
  for (const edit of [{channel:' '},{dataVersion:''},{keyId:null},{sequence:1.1},{sequence:-1},
    {sequence:Number.MAX_SAFE_INTEGER},{rollbackExpiresAt:0},{privateKey:publicKey},{base:input.directory}]) {
    await assert.rejects(signLocalUpdate({...input,...edit}),TypeError);
  }
  const file=join(input.base,'manifest.json');
  const base=JSON.parse(await readFile(file));
  for(const edit of [{applicationId:'other'},{target:{...base.target,architecture:'x86'}},{runtimeId:'other'}]) {
    await writeFile(file,JSON.stringify({...base,...edit}));
    await assert.rejects(signLocalUpdate(input),TypeError);
  }
  await assert.rejects(readFile(join(input.directory,'release.json')),{code:'ENOENT'});
});

const outputs=['release.json','release.sig'];

async function confirm(input,publicKey,expected){
  const bytes=await readFile(join(input.directory,outputs[0]));
  const signature=await readFile(join(input.directory,outputs[1]));
  assert.equal(signature.length,64);
  assert.ok(verify(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),bytes]),publicKey,signature));
  assert.deepEqual(JSON.parse(bytes),expected);
  assert.equal(expected.rollbackSequence,expected.sequence+1);
  assert.deepEqual((await fs.readdir(input.directory)).sort(),['manifest.json',...outputs]);
}

for(const name of outputs){
  for(const kind of ['file','directory','link','dangling']){
    test(name+' 자리에 '+kind+' 항목이 있으면 기존 출력과 반대편 이름을 보존한다',async t=>{
      const {input,publicKey}=await setup(t);
      const path=join(input.directory,name);
      const other=join(input.base,'existing');
      const sentinel='기존 내용';
      if(kind==='file')await writeFile(path,sentinel);
      else if(kind==='directory')await mkdir(path);
      else{
        if(kind==='link')await writeFile(other,sentinel);
        await fs.symlink(other,path);
      }
      const original=await fs.lstat(path,{bigint:true});
      const manifest=await readFile(join(input.directory,'manifest.json'));
      await assert.rejects(signLocalUpdate(input),{code:'EEXIST'});
      const names=(await fs.readdir(input.directory)).sort();
      t.diagnostic(JSON.stringify({name,kind,names}));
      assert.deepEqual(names,['manifest.json',name]);
      assert.deepEqual(await readFile(join(input.directory,'manifest.json')),manifest);
      assert.equal((await fs.lstat(path,{bigint:true})).ino,original.ino);
      if(kind==='link'||kind==='dangling')assert.equal(await fs.readlink(path),other);
      if(kind==='file'||kind==='link')assert.equal(await readFile(path,'utf8'),sentinel);
      if(kind==='dangling')await assert.rejects(fs.lstat(other),{code:'ENOENT'});
      if(kind==='directory')await fs.rmdir(path);
      else await fs.unlink(path);
      await confirm(input,publicKey,await signLocalUpdate(input));
    });
  }
}

test('파일 크기 제한으로 본문이 일부만 기록돼도 같은 폴더에 다시 서명한다',
  {skip:!['linux','darwin'].includes(process.platform)},async t=>{
    const {input,publicKey}=await setup(t);
    // 크기 제한과 신호 처리는 시험 자식에만 적용한다. 개인 키도 자식에서 새로 만든다.
    const script=`
      import {generateKeyPairSync} from 'node:crypto';
      const {signLocalUpdate}=await import(process.argv[3]);
      process.on('SIGXFSZ',()=>{});
      const [base,directory]=process.argv.slice(1);
      const {privateKey}=generateKeyPairSync('ed25519');
      try{
        await signLocalUpdate({base,directory,privateKey,keyId:'dev',channel:'s'.repeat(4096),
          dataVersion:'db1',sequence:9,rollbackExpiresAt:Math.floor(Date.now()/1000)+300});
      }catch(e){console.log(e.code);}
    `;
    const child=spawnSync('/bin/sh',['-c','ulimit -c 0 && ulimit -f 1 && exec "$@"','spinon-limit',
      process.execPath,'--input-type=module','-e',script,input.base,input.directory,
      new URL('../src/ota-release.mjs',import.meta.url).href],
      {encoding:'utf8',cwd:input.base,timeout:10000,env:{...process.env,NODE_DISABLE_COMPILE_CACHE:'1'}});
    assert.ifError(child.error);
    assert.equal(child.signal,null,child.stderr);
    assert.equal(child.status,0,child.stderr);
    assert.equal(child.stdout.trim(),'EFBIG');
    const names=(await fs.readdir(input.directory)).sort();
    t.diagnostic(JSON.stringify({error:'EFBIG',names}));
    assert.deepEqual(names,['manifest.json']);
    await confirm(input,publicKey,await signLocalUpdate(input));
  });

test('여러 순번을 동시에 서명해도 성공한 한 쌍을 유지한다',async t=>{
  const {input,publicKey}=await setup(t);
  const results=await Promise.allSettled(Array.from({length:12},(_,i)=>
    signLocalUpdate({...input,sequence:9+i*2})));
  const winners=results.filter(r=>r.status==='fulfilled');
  assert.equal(winners.length,1);
  for(const [i,r] of results.entries()){
    if(r.status==='rejected')assert.equal(r.reason.code,'EEXIST');
    else assert.equal(r.value.sequence,9+i*2);
  }
  await confirm(input,publicKey,winners[0].value);
});

// 테스트 프로세스 안에서 대상 출력의 한 동작만 실패시킨다. 원래 핸들로 실제 쓰기·닫기를 수행한다.
function interrupt(t,target,operation,before=async()=>{}){
  const open=fs.open;
  const code=operation==='writeFile'?'ENOSPC':'EIO';
  const error=Object.assign(new Error('지정한 파일 오류'),{code});
  t.mock.method(fs,'open',async(path,...args)=>{
    const handle=await open(path,...args);
    if(path===target){
      const original=handle[operation].bind(handle);
      t.mock.method(handle,operation,async(...params)=>{
        if(operation==='writeFile')await original(params[0].subarray(0,7));
        if(operation==='close')await original();
        await before();
        throw error;
      },{times:1});
    }
    return handle;
  });
  return error;
}

for(const name of outputs){
  for(const operation of ['stat','writeFile','sync','close']){
    test(name+'의 '+operation+' 실패를 정리하고 같은 순번으로 재시도한다',async t=>{
      const {input,publicKey}=await setup(t);
      const path=join(input.directory,name);
      const error=interrupt(t,path,operation,async()=>{
        if(operation==='writeFile')assert.equal((await fs.stat(path)).size,7);
      });
      await assert.rejects(signLocalUpdate(input),e=>e===error);
      t.mock.restoreAll();
      const names=await fs.readdir(input.directory);
      assert.deepEqual(names,['manifest.json']);
      await confirm(input,publicKey,await signLocalUpdate(input));
      t.diagnostic(JSON.stringify({name,operation,error:error.code,names,retry:true}));
    });
  }
}

test('실패 전에 바뀐 파일과 링크는 정리하지 않는다',async t=>{
  const {input}=await setup(t);
  const [body,signature]=outputs.map(name=>join(input.directory,name));
  const other=join(input.base,'manifest.json');
  const saved=await readFile(other);
  const error=interrupt(t,signature,'writeFile',async()=>{
    await fs.unlink(body);
    await writeFile(body,'다른 작업');
    await fs.unlink(signature);
    await fs.symlink(other,signature);
  });
  await assert.rejects(signLocalUpdate(input),e=>e===error);
  assert.equal(await readFile(body,'utf8'),'다른 작업');
  assert.equal(await fs.readlink(signature),other);
  assert.deepEqual(await readFile(other),saved);
});

test('파일 정리도 실패하면 최초 오류와 정리 오류를 함께 전달한다',async t=>{
  const {input}=await setup(t);
  const signature=join(input.directory,'release.sig');
  const first=interrupt(t,signature,'writeFile');
  const unlink=fs.unlink;
  const denied=Object.assign(new Error('삭제 실패'),{code:'EPERM'});
  t.mock.method(fs,'unlink',async path=>{
    if(path===signature)throw denied;
    return unlink(path);
  });
  await assert.rejects(signLocalUpdate(input),e=>{
    assert.ok(e instanceof AggregateError);
    assert.equal(e.cause,first);
    assert.deepEqual(e.errors,[first,denied]);
    return true;
  });
  assert.equal((await fs.stat(signature)).size,7);
  await assert.rejects(fs.lstat(join(input.directory,'release.json')),{code:'ENOENT'});
});

test('마지막 동기화 직후 교체된 이름과 짧아진 파일을 성공으로 돌려주지 않는다',async t=>{
  for(const kind of ['replace','truncate','remove']){
    const {input,publicKey}=await setup(t);
    const body=join(input.directory,'release.json');
    const signature=join(input.directory,'release.sig');
    const open=fs.open;
    t.mock.method(fs,'open',async(path,...args)=>{
      const handle=await open(path,...args);
      if(path===signature){
        const sync=handle.sync.bind(handle);
        t.mock.method(handle,'sync',async()=>{
          await sync();
          if(kind==='replace'){
            const bytes=await readFile(body);
            await fs.unlink(body);
            await writeFile(body,Buffer.alloc(bytes.length,65),{flag:'wx'});
          }else if(kind==='truncate')await fs.truncate(body,7);
          else await fs.unlink(body);
        });
      }
      return handle;
    });
    await assert.rejects(signLocalUpdate(input),{code:kind==='remove'?'ENOENT':'ESTALE'});
    t.mock.restoreAll();
    await assert.rejects(fs.lstat(signature),{code:'ENOENT'});
    if(kind==='replace'){
      const bytes=await readFile(body);
      assert.ok(bytes.length>7&&bytes.every(b=>b===65));
      await fs.unlink(body);
    }else await assert.rejects(fs.lstat(body),{code:'ENOENT'});
    await confirm(input,publicKey,await signLocalUpdate(input));
  }
});
