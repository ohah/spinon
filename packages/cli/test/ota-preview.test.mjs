import assert from 'node:assert/strict';
import { generateKeyPairSync, randomBytes } from 'node:crypto';
import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { readPolicy } from '../src/ota-preview.mjs';

function setup(t) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-policy-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const path=join(dir,'policy.json');
  const key=generateKeyPairSync('ed25519').publicKey.export({format:'jwk'});
  const value={applicationId:'dev.app',runtimeId:'1',platform:'android',architecture:'arm64-v8a',feature:'main',
    keyId:'dev',dataVersion:'1',channel:'stable',publicKey:[...Buffer.from(key.x,'base64url')]};
  const read=(changes={},platform='android')=>{
    writeFileSync(path,JSON.stringify({...value,...changes}));
    return readPolicy(path,platform,'dev.app','1');
  };
  return {dir,path,value,read};
}

test('서명 앱 대상은 공개 필드와 정확한 플랫폼과 ABI로 한정한다',t=>{
  const {value,read}=setup(t);
  assert.deepEqual(JSON.parse(read()),value);
  const target={platform:'ios',architecture:'arm64'};
  assert.deepEqual(JSON.parse(read(target,'ios')),{...value,...target});
  for (const changes of [target,{architecture:'arm64'},{applicationId:'other'},{runtimeId:1},{runtimeId:'2'},
    {channel:'stable\n'},{dataVersion:' '},{keyId:undefined},{feature:'other'},{privateKey:'invalid'},
    {publicKey:[...randomBytes(31)]},{publicKey:[...randomBytes(31),256]},{publicKey:[...randomBytes(31),-1]},
    {publicKey:Array(32).fill('7')}]) assert.throws(()=>read(changes),{code:'PROJECT'});
});

test('잘못된 파일과 링크를 거부하고 잘못된 설정의 원문을 진단에 남기지 않는다',t=>{
  const {path,dir}=setup(t);
  const link=join(dir,'link');
  symlinkSync(path,link);
  for (const raw of ['secret','secret'.repeat(6000),Buffer.of(0xff)]) {
    writeFileSync(path,raw);
    for (const name of [path,dir,link]) assert.throws(()=>readPolicy(name,'android','dev.app','1'),
      error=>error.code==='PROJECT' && !JSON.stringify(error).includes('secret'));
  }
});

test('서명 앱의 전송량 한도는 빌드 인자로만 넣고 설정 원문에는 허용하지 않는다',t=>{
  const {path,read,value}=setup(t);
  const original=read();
  const policy=n=>readPolicy(path,'android','dev.app','1',{'max-wire-bytes':n});
  for(const n of ['1','131072','276824064']){
    assert.deepEqual(JSON.parse(policy(n)),{...value,maxWireBytes:Number(n)});
  }
  for(const n of ['0','-1','01','1e1',' 1','276824065']){
    assert.throws(()=>policy(n),{code:'USAGE'});
  }
  assert.equal(readPolicy(path,'android','dev.app','1'),original);
  assert.throws(()=>read({maxWireBytes:131072}),{code:'PROJECT'});
  assert.throws(()=>policy('100'),{code:'PROJECT'});
});

test('추가 기록 한도는 앱에만 u64 그대로 넣고 전송 한도와 구분한다',t=>{
  const {path,read,value}=setup(t);
  const original=read();
  const policy=(n,extra={})=>readPolicy(path,'android','dev.app','1',{'max-staging-bytes':n,...extra});
  for(const n of ['0','1','655360','9007199254740991','9007199254740992','9007199254740993','18446744073709551615']){
    assert.equal(policy(n),original.slice(0,-1)+',"maxStagingBytes":'+n+'}');
    assert.equal(policy(n,{'max-wire-bytes':'1'}),original.slice(0,-1)+',"maxWireBytes":1,"maxStagingBytes":'+n+'}');
  }
  assert.equal(policy(undefined),original);
  assert.deepEqual(JSON.parse(policy('0')),{...value,maxStagingBytes:0});
  for(const n of ['','00','01','-0','-1','+1','0.5','1e4',' 1','1\n','１２','18446744073709551616',
    '100000000000000000000',null,false,1,1n]){
    assert.throws(()=>policy(n),{code:'USAGE'});
  }
  assert.throws(()=>policy('0',{'max-wire-bytes':'0'}),{code:'USAGE'});
  assert.throws(()=>read({maxStagingBytes:2}),{code:'PROJECT'});
  assert.throws(()=>policy('3'),{code:'PROJECT'});
});

test('앱 설정의 길이는 공백과 다국어를 포함한 UTF-8 원문으로 센다',t=>{
  const {path,read,value}=setup(t);
  const original=read({dataVersion:'문서'});
  for(const bytes of [32767,32768,32769]){
    const raw=original+' '.repeat(bytes-Buffer.byteLength(original));
    writeFileSync(path,raw);
    const policy=()=>readPolicy(path,'android','dev.app','1');
    if(bytes>32768)assert.throws(policy,{code:'PROJECT'});
    else assert.deepEqual(JSON.parse(policy()),{...value,dataVersion:'문서'});
  }
});
