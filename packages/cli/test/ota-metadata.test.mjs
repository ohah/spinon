import assert from 'node:assert/strict';
import {readPolicy} from '../src/ota-preview.mjs';
import {generateKeyPairSync,sign,verify} from 'node:crypto';
import {mkdir,mkdtemp,readFile,readdir,rename,rm,symlink,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {digest,writeLocalGraph} from '../src/graph-files.mjs';
import {signLocalUpdate} from '../src/ota-release.mjs';
import {localRelease} from '../src/publisher.mjs';

const target={platform:'ios',architecture:'arm64'};
const host={applicationId:'app',runtimeId:'r1'};
const limit=4*1024*1024;
const signed=32768;

async function graph(path,snapshotId,code,length){
  const data=Buffer.from(code);
  const id='sha256:'+digest(data);
  const manifest={graphSchemaVersion:1,snapshotId,...host,target,
    features:[{id:'main',entryChunkId:'a'}],
    chunks:[{id:'a',kind:'entry',moduleFormat:'esm',javascriptResourceId:'app',resourceIds:[],dependencies:[]}],
    resources:[{id:'app',objectId:id,kind:'javascript',mediaType:'text/javascript'}],
    objects:[{id,sizeBytes:data.length}]};
  await writeLocalGraph(path,{manifest,files:new Map([[id,data]])});
  const name=join(path,'manifest.json');
  const raw=await readFile(name);
  if(length)await writeFile(name,Buffer.concat([raw,Buffer.alloc(length-raw.length,32)]));
  return digest(await readFile(name));
}

async function setup(t,{bodyBytes,baseBytes,nextBytes}={}){
  const dir=await mkdtemp(join(tmpdir(),'spinon-metadata-'));
  t.after(()=>rm(dir,{recursive:true,force:true}));
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  const base=join(dir,'base'),directory=join(dir,'next'),config=join(dir,'target.json');
  const auth={channel:'stable',keyId:'dev',dataVersion:'데이터'};
  const time={sequence:1,rollbackExpiresAt:Math.floor(Date.now()/1000)+600};
  let snapshotId='B';
  if(bodyBytes){
    // 개별 문자열의 UTF-8 길이는 유효하더라도 JSON 이스케이프 뒤 길이는 달라진다.
    auth.keyId='"'.repeat(4096);
    auth.channel='\\'.repeat(4096);
    auth.dataVersion='한'+'\\'.repeat(4093);
    const fixed=Buffer.byteLength(JSON.stringify({releaseSchemaVersion:1,...auth,snapshotId:'',
      graphSha256:'0'.repeat(64),baseSha256:'0'.repeat(64),...time,rollbackSequence:2}));
    const left=bodyBytes-fixed;
    snapshotId='"'.repeat(Math.floor(left/2))+'x'.repeat(left%2);
    assert.ok(Buffer.byteLength(snapshotId)<=4096);
  }
  const baseSha256=await graph(base,'A','globalThis.n=1;',baseBytes);
  const graphSha256=await graph(directory,snapshotId,'globalThis.n=2;',nextBytes);
  await writeFile(config,JSON.stringify({...host,...target,...auth,feature:'main',
    publicKey:[...Buffer.from(publicKey.export({format:'jwk'}).x,'base64url')]}));
  const input={base,directory,privateKey,...auth,...time};
  const check=()=>localRelease('pack-local',{config,base,graph:directory,'dry-run':true});
  return {input,check,config,graphSha256,baseSha256,publicKey,snapshotId};
}

for(const [field,max] of [['bodyBytes',signed],['baseBytes',limit],['nextBytes',limit]]){
  for(const length of [max-1,max,max+1]){
    test(field+' '+length+'바이트를 서명기와 Rust 수신 기준에 대조한다',async t=>{
      const {input,check,graphSha256,baseSha256,publicKey,snapshotId}=await setup(t,{[field]:length});
      const before=await readdir(input.directory);
      let error;
      try {await signLocalUpdate(input);} catch(e){error=e;}
      if(!error){
        const bytes=await readFile(join(input.directory,'release.json'));
        if(field==='bodyBytes')assert.equal(bytes.length,length);
        const release=JSON.parse(bytes);
        assert.equal(release.graphSha256,graphSha256);
        assert.equal(release.baseSha256,baseSha256);
        assert.equal(verify(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),bytes]),publicKey,
          await readFile(join(input.directory,'release.sig'))),true);
        let loader;
        try {loader=check();} catch(e){loader=e.details?.reason ?? e.code;}
        t.diagnostic(JSON.stringify({field,length,sign:true,loader:loader?.snapshotId===snapshotId?'ok':loader}));
        assert.equal(loader?.snapshotId===snapshotId,true);
      }else{
        t.diagnostic(JSON.stringify({field,length,sign:false,error:error.name}));
        assert.equal(length,max+1);
        assert.ok(error instanceof TypeError);
        assert.match(error.message,field==='bodyBytes'?/release\.json.*32768/:/manifest\.json.*4194304/);
        assert.deepEqual(await readdir(input.directory),before);
        if(field==='bodyBytes'){
          const file=join(input.directory,'manifest.json');
          const manifest=JSON.parse(await readFile(file));
          await writeFile(file,JSON.stringify({...manifest,snapshotId:'B'}));
        }else{
          const file=join(field==='baseBytes'?input.base:input.directory,'manifest.json');
          await writeFile(file,(await readFile(file)).subarray(0,max));
        }
        await signLocalUpdate(input);
        assert.equal(check().snapshotId,field==='bodyBytes'?'B':snapshotId);
      }
      assert.equal(Boolean(error),length>max);
    });
  }
}

for(const part of ['base','directory']){
  for(const invalid of ['link','folder','utf8','bom','missing']){
    test(part+' 매니페스트 '+invalid+' 오류에서 기존 출력과 원본을 보존한다',async t=>{
      const {input,check}=await setup(t);
      const path=join(input[part],'manifest.json');
      const original=path+'.saved';
      const raw=await readFile(path);
      await rename(path,original);
      if(invalid==='link')await symlink(original,path);
      if(invalid==='folder')await mkdir(path);
      if(invalid==='utf8'){
        // 문자열 안의 잘못된 바이트는 묵시적으로 대체해도 JSON 문법이 성립한다.
        const bytes=Buffer.from(raw);
        bytes[bytes.indexOf('"javascript"')+1]=0xff;
        await writeFile(path,bytes);
      }
      if(invalid==='bom')await writeFile(path,Buffer.concat([Buffer.from([239,187,191]),raw]));
      const sig=join(input.directory,'release.sig');
      await writeFile(sig,'기존 파일');
      await assert.rejects(signLocalUpdate(input),invalid==='missing'?{code:'ENOENT'}:TypeError);
      await assert.rejects(readFile(join(input.directory,'release.json')),{code:'ENOENT'});
      assert.equal(await readFile(sig,'utf8'),'기존 파일');
      assert.deepEqual(await readFile(original),raw);
      await rm(sig);
      await rm(path,{force:true,recursive:true});
      await rename(original,path);
      await signLocalUpdate(input);
      assert.equal(check().snapshotId,'B');
    });
  }
}

test('서명 충돌을 해소한 같은 그래프를 Rust에서 발행하고 복구 승인을 그대로 수신한다',async t=>{
  const {input,check,config,graphSha256,baseSha256}=await setup(t);
  const signature=join(input.directory,'release.sig');
  const dir=join(input.base,'..');
  const store=join(dir,'registry'),out=join(dir,'pulled');
  const options={store,config,base:input.base};
  await writeFile(signature,'기존 파일');
  await assert.rejects(signLocalUpdate(input),{code:'EEXIST'});
  await assert.rejects(readFile(join(input.directory,'release.json')),{code:'ENOENT'});
  assert.equal(await readFile(signature,'utf8'),'기존 파일');
  await rm(signature);
  const release=await signLocalUpdate(input);
  assert.equal(release.sequence,1);
  assert.equal(release.rollbackSequence,2);
  assert.equal(release.graphSha256,graphSha256);
  assert.equal(release.baseSha256,baseSha256);
  const measured=check();
  assert.equal(measured.snapshotId,'B');
  const sent=localRelease('publish-local',{...options,graph:input.directory});
  const received=localRelease('pull-local',{...options,out});
  assert.equal(sent.snapshotId,'B');
  assert.equal(received.snapshotId,'B');
  for(const name of ['manifest.json','release.json','release.sig']){
    assert.deepEqual(await readFile(join(out,name)),await readFile(join(input.directory,name)));
  }
  t.diagnostic(JSON.stringify({sequence:release.sequence,rollbackSequence:release.rollbackSequence,
    measured:measured.snapshotId,published:sent.snapshotId,received:received.snapshotId}));
});

// Rust도 변경한 원문을 검사하도록 그 해시로 별도 시험 승인을 만든다.
async function checkRawGraph(input,check,part,raw,release){
  const body=Buffer.from(JSON.stringify({...release,
    [part==='base'?'baseSha256':'graphSha256']:digest(raw)}));
  const signature=sign(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),body]),input.privateKey);
  await writeFile(join(input.directory,'release.json'),body,{flag:'wx'});
  await writeFile(join(input.directory,'release.sig'),signature,{flag:'wx'});
  const reason=rustResult(check);
  await removeApproval(input);
  return reason;
}

async function removeApproval(input){
  for(const name of ['release.json','release.sig'])await rm(join(input.directory,name));
}

function rustResult(check){
  try{return check().snapshotId;}catch(error){return error.details?.reason ?? error.code;}
}

const graphCases=[
  ['root','"graphSchemaVersion":1','"graphSchemaVersion":2,"graphSchemaVersion":1'],
  ['escape','"snapshotId"','"snapshot\\u0049d" \n : "X", "snapshotId"'],
  ['target','"platform"','"platform":"ios","platform"'],
  ['feature','"entryChunkId"','"entryChunkId":"a","entryChunkId"'],
  ['chunk','"dependencies"','"dependencies":[],"dependencies"'],
  ['resource','"mediaType"','"mediaType":"other","mediaType"'],
  ['object','"sizeBytes"','"sizeBytes":0,"size\\u0042ytes"'],
  ['version-decimal','"graphSchemaVersion":1','"graphSchemaVersion":1.000000000000000001'],
  ['version-exponent','"graphSchemaVersion":1','"graphSchemaVersion":1e0'],
  ['size-decimal','"sizeBytes":15','"sizeBytes":15.0'],
  ['size-overflow','"sizeBytes":15','"sizeBytes":18446744073709551616'],
  ['surrogate','"text/javascript"','"text/\\udc00"'],
];

for(const part of ['base','directory']){
  for(const [name,find,replace] of graphCases){
    test('입력 JSON '+part+' '+name+' 거부와 같은 순번 재시도',async t=>{
      const {input,check}=await setup(t);
      const release=await signLocalUpdate(input);
      await removeApproval(input);
      const path=join(input[part],'manifest.json');
      const original=await readFile(path,'utf8');
      const raw=original.replace(find,replace);
      assert.notEqual(raw,original);
      await writeFile(path,raw);
      const rust=await checkRawGraph(input,check,part,raw,release);
      const before=await readdir(input.directory);
      let error;
      try{await signLocalUpdate(input);}catch(e){error=e;}
      t.diagnostic(JSON.stringify({part,name,rust,node:error?.name ?? 'accepted'}));
      assert.ok(error instanceof TypeError);
      assert.match(error.message,/manifest\.json/);
      assert.deepEqual(await readdir(input.directory),before);
      assert.equal(await readFile(path,'utf8'),raw);
      assert.equal(rust,'Graph(Format)');
      await writeFile(path,original);
      assert.deepEqual(await signLocalUpdate(input),release);
      assert.equal(check().snapshotId,'B');
    });
  }
}

for(const [name,edit] of [
  ['bom',s=>'\ufeff'+s],
  ['channel',s=>s.replace('"channel"','"ch\\u0061nnel":"secret","channel"')],
  ['publicKey',s=>s.replace('"publicKey"','"publicKey":[],"publicKey"')],
  ['decimal',s=>s.replace(/\[\d+/,'$&.0')],
  ['exponent',s=>s.replace(/\[\d+/,'$&E+0')],
  ['negative-zero',s=>s.replace(/\[\d+/,'[-0')],
]){
  test('입력 JSON 앱 설정 '+name+' 거부 후 원본 복구',async t=>{
    const {input,config,check}=await setup(t);
    await signLocalUpdate(input);
    const read=()=>readPolicy(config,'ios','app','r1');
    const original=await readFile(config,'utf8');
    const raw=edit(original);
    assert.notEqual(raw,original);
    await writeFile(config,raw);
    const rust=rustResult(check);
    let error;
    try{read();}catch(e){error=e;}
    t.diagnostic(JSON.stringify({part:'policy',name,rust,node:error?.code ?? 'accepted'}));
    assert.equal(error?.code,'PROJECT');
    assert.doesNotMatch(error.message+JSON.stringify(error),/secret/);
    assert.equal(rust,'Format');
    await writeFile(config,original);
    assert.deepEqual(JSON.parse(read()),JSON.parse(original));
    assert.equal(check().snapshotId,'B');
  });
}

test('입력 JSON 공백과 이스케이프를 보존해 발행하고 원문 그대로 수신한다',async t=>{
  const {input,config,check}=await setup(t);
  const escaped='"대상 \\"id\\":1e0, { [ ] } \\\\ \\ud83d\\udcc4"';
  const expected=JSON.parse(escaped);
  const raw=async path=>{
    const text=await readFile(path,'utf8');
    const bytes=Buffer.from('\n\t'+text.replace('"runtimeId":','"runt\\u0069meId" \r\n : ')+ ' ');
    await writeFile(path,bytes);
    return bytes;
  };
  const prior=await raw(join(input.base,'manifest.json'));
  const path=join(input.directory,'manifest.json');
  const current=Buffer.from((await raw(path)).toString().replace('"B"',escaped));
  await writeFile(path,current);
  const policy=await raw(config);
  assert.deepEqual(JSON.parse(readPolicy(config,'ios','app','r1')),JSON.parse(policy));
  const approval=await signLocalUpdate(input);
  assert.equal(approval.baseSha256,digest(prior));
  assert.equal(approval.graphSha256,digest(current));
  assert.equal(check().snapshotId,expected);
  const store=join(input.base,'..','registry'),out=join(input.base,'..','pulled');
  const options={store,config,base:input.base};
  assert.equal(localRelease('publish-local',{...options,graph:input.directory}).snapshotId,expected);
  assert.equal(localRelease('pull-local',{...options,out}).snapshotId,expected);
  for(const name of ['manifest.json','release.json','release.sig']){
    assert.deepEqual(await readFile(join(out,name)),await readFile(join(input.directory,name)));
  }
  t.diagnostic(JSON.stringify({measured:true,published:true,pulled:true,rawEqual:true}));
});
