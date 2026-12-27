import assert from 'node:assert/strict';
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
